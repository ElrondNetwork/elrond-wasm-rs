use std::{ops::Deref, sync::Arc};

use multiversx_chain_vm_executor::{InstanceConfig, OpcodeVersion};

use crate::{builtin_functions::BuiltinFunctionContainer, schedule::GasSchedule};

pub struct VMConfig {
    pub builtin_functions: BuiltinFunctionContainer,
    pub opcode_version: OpcodeVersion,
    pub gas_schedule: GasSchedule,
    pub insert_ghost_accounts: bool,
}

impl Default for VMConfig {
    fn default() -> Self {
        Self {
            builtin_functions: Default::default(),
            opcode_version: OpcodeVersion::V1_0,
            gas_schedule: Default::default(),
            insert_ghost_accounts: false,
        }
    }
}

#[derive(Clone, Default)]
pub struct VMConfigRef(Arc<VMConfig>);

impl VMConfig {
    pub fn new() -> Self {
        Self::default()
    }
}

impl VMConfigRef {
    pub fn new() -> Self {
        VMConfigRef(Arc::new(VMConfig::new()))
    }

    pub fn change_gas_schedule(&mut self, gas_schedule: GasSchedule) {
        let vm_config =
            Arc::get_mut(&mut self.0).expect("cannot change gas schedule during execution");
        vm_config.gas_schedule = gas_schedule;
    }

    pub fn change_opcode_version(&mut self, opcode_version: OpcodeVersion) {
        let vm_config =
            Arc::get_mut(&mut self.0).expect("cannot change opcode version during execution");
        vm_config.opcode_version = opcode_version;
    }

    /// The executor configuration for the current opcode version and gas schedule.
    ///
    /// Everything else is left at its default: no unmetered locals and no `memory.grow`
    /// allowance, which is what the VM has always passed.
    pub fn get_instance_config(&self) -> InstanceConfig {
        InstanceConfig {
            opcode_version: self.opcode_version,
            operator_cost_table: self
                .gas_schedule
                .wasm_opcode_cost
                .operator_cost_table
                .clone(),
            local_allocate_cost: self.gas_schedule.wasm_opcode_cost.local_allocate,
            ..Default::default()
        }
    }

    pub fn set_insert_ghost_accounts(&mut self, insert_ghost_accounts: bool) {
        let vm_config = Arc::get_mut(&mut self.0).expect("cannot configure VM during execution");
        vm_config.insert_ghost_accounts = insert_ghost_accounts;
    }
}

impl Deref for VMConfigRef {
    type Target = VMConfig;

    fn deref(&self) -> &Self::Target {
        self.0.deref()
    }
}
