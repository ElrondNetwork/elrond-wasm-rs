mod runtime_instance_call;
mod runtime_instance_call_default;

pub use runtime_instance_call::{RuntimeInstanceCall, RuntimeInstanceCallLambda};
pub use runtime_instance_call_default::RuntimeInstanceCallLambdaDefault;

use std::{
    ops::Deref,
    sync::{Arc, RwLock, Weak},
};

use multiversx_chain_vm_executor::{CompilationOptions, Executor};

use crate::{
    blockchain::VMConfigRef,
    display_util::address_hex,
    host::context::{TxContext, TxContextRef},
};

pub struct Runtime {
    pub vm_ref: VMConfigRef,
    executor: Box<dyn Executor + Send + Sync>,
    context_cell: RwLock<Option<TxContextRef>>,
}

#[derive(Clone)]
pub struct RuntimeRef(Arc<Runtime>);

#[derive(Clone)]
pub struct RuntimeWeakRef(Weak<Runtime>);

impl Runtime {
    pub fn new(vm_ref: VMConfigRef, executor: Box<dyn Executor + Send + Sync>) -> Self {
        Runtime {
            vm_ref,
            executor,
            context_cell: RwLock::new(None),
        }
    }

    pub fn get_executor_context(&self) -> TxContextRef {
        self.context_cell
            .read()
            .unwrap()
            .clone()
            .expect("no executor context configured")
    }

    fn set_executor_context(&self, value: Option<TxContextRef>) {
        let mut cell_ref = self.context_cell.write().unwrap();
        *cell_ref = value;
    }

    /// Makes `tx_context_ref` the current execution until the returned guard is dropped.
    fn enter_executor_context(&self, tx_context_ref: TxContextRef) -> ExecutorContextGuard<'_> {
        let previous = self
            .context_cell
            .write()
            .unwrap()
            .replace(tx_context_ref);

        ExecutorContextGuard {
            runtime: self,
            previous,
        }
    }
}

/// Keeps one execution current, and puts back whatever was current before.
///
/// The executor resolves the current execution when a VM hook is called, not when the
/// instance was created, so the context has to stay armed for the whole call rather than just
/// for instantiation. That makes saving the previous value load-bearing: a contract calling
/// another contract re-enters `execute`, and the nested call must not leave its caller
/// without a context when it finishes. Restoring on `Drop` also means a panic inside a
/// contract cannot strand the slot.
///
/// The saved values form a stack, held on the Rust call stack — one frame per nesting level,
/// which is exactly the nesting the VM already has.
struct ExecutorContextGuard<'a> {
    runtime: &'a Runtime,
    previous: Option<TxContextRef>,
}

impl Drop for ExecutorContextGuard<'_> {
    fn drop(&mut self) {
        self.runtime.set_executor_context(self.previous.take());
    }
}

impl RuntimeRef {
    pub fn new(vm_ref: VMConfigRef, executor: Box<dyn Executor + Send + Sync>) -> Self {
        RuntimeRef(Arc::new(Runtime::new(vm_ref, executor)))
    }

    pub fn downgrade(&self) -> RuntimeWeakRef {
        RuntimeWeakRef(Arc::downgrade(&self.0))
    }

    pub fn get_mut(&mut self) -> &mut Runtime {
        Arc::get_mut(&mut self.0).expect(
            "RuntimeRef cannot grant mutable access, because more than one strong reference exists",
        )
    }

    /// Helpful for initializing a runtime that contain executors
    /// that need to reference back to the runtime itself.
    ///
    /// The initializer function receives weak pointer references,
    /// because circular strong references ensure a memory leak.
    pub fn new_cyclic<F>(init_fn: F) -> RuntimeRef
    where
        F: FnOnce(RuntimeWeakRef) -> Runtime,
    {
        let runtime_arc = Arc::new_cyclic(|weak| init_fn(RuntimeWeakRef(weak.clone())));
        RuntimeRef(runtime_arc)
    }
}

impl Deref for RuntimeRef {
    type Target = Runtime;

    fn deref(&self) -> &Self::Target {
        self.0.deref()
    }
}

impl RuntimeWeakRef {
    pub fn upgrade(&self) -> RuntimeRef {
        RuntimeRef(
            self.0
                .upgrade()
                .expect("RuntimeWeakRef points to a dropped reference"),
        )
    }
}

impl RuntimeRef {
    /// Executes smart contract call using the given tx context, and the configured executor.
    ///
    /// It is possible to customize the specific instance call using the given lambda argument.
    /// Default it is the `instance_call` function.
    pub fn execute<F>(&self, tx_context: TxContext, call_lambda: F) -> TxContext
    where
        F: RuntimeInstanceCallLambda,
    {
        let func_name = tx_context.tx_input_box.func_name.clone();
        let contract_code = get_contract_identifier(&tx_context);
        let gas_limit = tx_context.input_ref().gas_limit;

        let tx_context_ref = TxContextRef::new(Arc::new(tx_context));

        let context_guard = self.enter_executor_context(tx_context_ref.clone());

        let compilation_options = CompilationOptions {
            opcode_config: Arc::new(self.vm_ref.get_opcode_config()),
            ..Default::default()
        };

        let mut instance = self
            .executor
            .new_instance(contract_code.as_slice(), &compilation_options)
            .expect("error instantiating executor instance");

        call_lambda.call(RuntimeInstanceCall {
            instance: &mut *instance,
            func_name: func_name.as_str(),
            gas_limit,
            tx_context_ref: &tx_context_ref,
        });

        std::mem::drop(instance);
        std::mem::drop(context_guard);

        Arc::into_inner(tx_context_ref.0)
            .expect("cannot extract final TxContext from stack because of lingering references")
    }
}

fn get_contract_identifier(tx_context: &TxContext) -> Vec<u8> {
    tx_context
        .tx_cache
        .with_account(&tx_context.tx_input_box.to, |account| {
            account.contract_path.clone().unwrap_or_else(|| {
                panic!(
                    "Recipient account is not a smart contract {}",
                    address_hex(&tx_context.tx_input_box.to)
                )
            })
        })
}
