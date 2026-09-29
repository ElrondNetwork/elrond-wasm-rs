use multiversx_chain_vm_executor::{Executor, OpcodeConfig, VMHooks};
use multiversx_chain_vm_executor_wasmer_experimental::{
    ExperimentalExecutor, ExperimentalExecutorRuntimeRef, ExperimentalInstanceState,
    ExperimentalVMHooksBuilder,
};
use std::sync::Arc;

use crate::host::{
    context::TxContextRef,
    runtime::RuntimeWeakRef,
    vm_hooks::{TxVMHooksContext, VMHooksDispatcher},
};

pub fn new_experimental_executor(runtime_ref: RuntimeWeakRef) -> Box<dyn Executor + Send + Sync> {
    Box::new(ExperimentalExecutor::new(Box::new(runtime_ref)))
}

impl ExperimentalExecutorRuntimeRef for RuntimeWeakRef {
    fn vm_hooks_builder(&self) -> Box<dyn ExperimentalVMHooksBuilder> {
        let runtime = self.upgrade();
        let tx_context_ref = runtime.get_executor_context();
        Box::new(ExperimentalTxContextVMHooksBuilder::new(tx_context_ref))
    }

    fn opcode_config(&self) -> Arc<OpcodeConfig> {
        let runtime = self.upgrade();
        let opcode_config = runtime.vm_ref.get_opcode_config();
        Arc::new(opcode_config)
    }
}

/// Combines the VM's `TxContextRef` with the `ExperimentalInstanceState` from the executor,
/// to create the `VMHooks.
pub struct ExperimentalTxContextVMHooksBuilder {
    tx_context_ref: TxContextRef,
}

impl ExperimentalTxContextVMHooksBuilder {
    pub fn new(tx_context_ref: TxContextRef) -> Self {
        ExperimentalTxContextVMHooksBuilder { tx_context_ref }
    }
}

impl ExperimentalVMHooksBuilder for ExperimentalTxContextVMHooksBuilder {
    fn with_vm_hooks(
        &self,
        instance_state_ref: &mut ExperimentalInstanceState,
        f: &mut dyn FnMut(&mut dyn VMHooks),
    ) {
        let vh_context = TxVMHooksContext::new(self.tx_context_ref.clone(), instance_state_ref);
        let mut dispatcher = VMHooksDispatcher::new(vh_context);
        f(&mut dispatcher);
    }
}
