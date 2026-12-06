use std::{mem::MaybeUninit, ops::Deref};

use multiversx_chain_vm_executor::OperatorCostTable;
use serde::{Deserialize, Serialize};

use crate::schedule::gas_schedule_sections::ManagedMapAPICost;

use super::gas_schedule_sections::{
    BaseOperationCost, BaseOpsAPICost, BigFloatAPICost, BigIntAPICost, BuiltInCost, CryptoAPICost,
    DynamicStorageLoad, EthAPICost, ManagedBufferAPICost, MaxPerTransaction,
    MetaChainSystemSCsCost,
};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct GasSchedule {
    #[serde(rename = "BuiltInCost")]
    pub builtin_cost: BuiltInCost,
    #[serde(rename = "MetaChainSystemSCsCost")]
    pub metachain_system_scs_cost: MetaChainSystemSCsCost,
    #[serde(rename = "BaseOperationCost")]
    pub base_operation_cost: BaseOperationCost,
    #[serde(rename = "BaseOpsAPICost")]
    pub base_ops_api_cost: BaseOpsAPICost,
    #[serde(rename = "EthAPICost")]
    pub eth_api_cost: EthAPICost,
    #[serde(rename = "BigIntAPICost")]
    pub big_int_api_cost: BigIntAPICost,
    #[serde(rename = "CryptoAPICost")]
    pub crypto_api_cost: CryptoAPICost,
    #[serde(rename = "ManagedBufferAPICost")]
    pub managed_buffer_api_cost: ManagedBufferAPICost,
    #[serde(rename = "BigFloatAPICost")]
    pub big_float_api_cost: BigFloatAPICost,
    #[serde(rename = "ManagedMapAPICost")]
    pub managed_map_api_cost: ManagedMapAPICost,
    #[serde(rename = "WASMOpcodeCost")]
    pub wasm_opcode_cost: WasmOpcodeCost,
    #[serde(rename = "MaxPerTransaction")]
    pub max_per_transaction: MaxPerTransaction,
    #[serde(rename = "DynamicStorageLoad")]
    pub dynamic_storage_load: DynamicStorageLoad,
}

/// The `WASMOpcodeCost` section of the gas schedule: the cost of each operator, and of each
/// declared local.
///
/// The executor takes the two apart — the operator costs as
/// [`InstanceConfig::operator_cost_table`](multiversx_chain_vm_executor::InstanceConfig::operator_cost_table),
/// the local cost as
/// [`InstanceConfig::local_allocate_cost`](multiversx_chain_vm_executor::InstanceConfig::local_allocate_cost)
/// — while the gas schedule keeps them in one section, as the Go VM's does.
///
/// Derefs to the operator costs, so `wasm_opcode_cost.opcode_nop` reads as before.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct WasmOpcodeCost {
    #[serde(flatten)]
    pub operator_cost_table: OperatorCostTable,

    /// The cost of each declared local, beyond the unmetered ones.
    #[serde(rename = "LocalAllocate")]
    pub local_allocate: u32,
}

impl Deref for WasmOpcodeCost {
    type Target = OperatorCostTable;

    fn deref(&self) -> &Self::Target {
        &self.operator_cost_table
    }
}

impl GasSchedule {
    pub fn from_toml_str(content: &str) -> Result<Self, toml::de::Error> {
        let full_schedule: GasSchedule = toml::from_str(content)?;
        Ok(full_schedule)
    }

    /// TODO: safer to replace with auto-generated zero const initializer
    pub const fn zeroed() -> GasSchedule {
        unsafe { MaybeUninit::zeroed().assume_init() }
    }
}
