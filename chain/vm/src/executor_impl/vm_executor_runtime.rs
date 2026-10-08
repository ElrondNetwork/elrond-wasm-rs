use multiversx_chain_core::types::ReturnCode;
use multiversx_chain_vm_executor::{
    BreakpointValueLegacy, ExecutorRuntime, InstanceState, VMHooks, VMHooksEarlyExit,
};

use crate::host::{
    runtime::RuntimeWeakRef,
    vm_hooks::{TxVMHooksContext, VMHooksDispatcher},
};

/// The VM behind every executor it creates, whichever backend that is.
///
/// One implementation serves Wasmer 2.2 and Wasmer 6 alike, which is the point: the backends
/// differ in how they call hooks, not in what the host has to provide.
impl ExecutorRuntime for RuntimeWeakRef {
    fn with_vm_hooks(
        &self,
        instance_state: &mut dyn InstanceState,
        f: &mut dyn FnMut(&mut dyn VMHooks),
    ) {
        // Resolved here, per hook call, rather than captured when the instance was created.
        // The runtime keeps the current execution armed for the whole call, so this is the
        // transaction the contract is actually running in — which is what would make an
        // instance safe to reuse across transactions.
        let runtime = self.upgrade();
        let tx_context_ref = runtime.get_executor_context();

        let vh_context = TxVMHooksContext::new(tx_context_ref, instance_state);
        let mut dispatcher = VMHooksDispatcher::new(vh_context);
        f(&mut dispatcher);
    }

    /// Only Wasmer 2.2 asks: its hooks have no way to return an early exit, so the executor
    /// halts the instance through the breakpoint global instead. The codes are this VM's own
    /// `ReturnCode`s, which is why the executor cannot map them itself.
    fn early_exit_breakpoint(&self, early_exit: &VMHooksEarlyExit) -> BreakpointValueLegacy {
        match ReturnCode::from_u64(early_exit.code) {
            Some(ReturnCode::OutOfGas) => BreakpointValueLegacy::OutOfGas,
            Some(ReturnCode::UserError) => BreakpointValueLegacy::SignalError,
            _ => BreakpointValueLegacy::ExecutionFailed,
        }
    }
}
