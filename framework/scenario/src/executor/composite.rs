use multiversx_chain_vm_executor::{
    Executor, ForeignMessage, Instance, InstanceConfig, InstanceCreationError,
    InstanceFromCacheError,
};
use std::{fmt, sync::Arc};

/// An executor that delegates instance creation to several other executors.
///
/// The executors are tried one after the other. When one does not have the contract
/// ([`InstanceCreationError::ContractNotAvailable`]: a debug executor that does not know it, or
/// a wasm executor given a `MISSING:` placeholder), the next one is tried.
pub struct CompositeExecutor {
    executors: Vec<Box<dyn Executor + Send + Sync>>,
}

impl fmt::Debug for CompositeExecutor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CompositeExecutor").finish()
    }
}

impl CompositeExecutor {
    pub fn new(executors: Vec<Box<dyn Executor + Send + Sync>>) -> Self {
        CompositeExecutor { executors }
    }
}

impl Executor for CompositeExecutor {
    fn new_instance(
        &self,
        wasm_bytes: &[u8],
        instance_config: Arc<InstanceConfig>,
    ) -> Result<Box<dyn Instance>, InstanceCreationError> {
        for executor in &self.executors {
            match executor.new_instance(wasm_bytes, instance_config.clone()) {
                Ok(instance) => return Ok(instance),
                Err(InstanceCreationError::ContractNotAvailable(_)) => {}
                Err(err) => return Err(err),
            }
        }

        Err(InstanceCreationError::ContractNotAvailable(
            ForeignMessage::new("contract not found"),
        ))
    }

    fn new_instance_from_cache(
        &self,
        _cache_bytes: &[u8],
        _instance_config: Arc<InstanceConfig>,
    ) -> Result<Box<dyn Instance>, InstanceFromCacheError> {
        panic!("DebugSCExecutor new_instance_from_cache not supported")
    }
}
