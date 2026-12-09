use multiversx_sc_scenario::imports::*;

const OWNER_ADDRESS: TestAddress = TestAddress::new("owner");
// const SC_ADDRESS: TestSCAddress = TestSCAddress::new("memory-copy");
const CODE_PATH: FilePath = FilePath("memory-copy.wasm");

/// `memory-copy.wasm` uses `memory.copy`, a bulk memory instruction. No opcode version the
/// executor offers allows bulk memory yet, so the module is rejected when it is compiled, and
/// the VM fails to create the instance.
///
/// When bulk memory support lands, with an opcode version that allows it, these tests should
/// select that version and expect the deploy to succeed.
#[allow(unused)]
fn opcode_version_test(mut world: ScenarioWorld) {
    world.account(OWNER_ADDRESS).nonce(1);

    world
        .tx()
        .from(OWNER_ADDRESS)
        .gas(1500)
        .raw_deploy()
        .code(CODE_PATH)
        .run();
}

#[test]
#[cfg(feature = "wasmer-prod")]
#[should_panic = "error instantiating executor instance"]
fn opcode_version_wasmer_prod() {
    let world = ScenarioWorld::new()
        .executor_config(ExecutorConfig::Custom(
            multiversx_chain_vm_wasmer_prod::new_prod_executor,
        ))
        .gas_schedule(GasScheduleVersion::V8)
        .opcode_version(OpcodeVersion::V1_0);
    opcode_version_test(world);
}

#[test]
#[cfg_attr(not(feature = "wasmer-experimental"), ignore)]
#[should_panic = "error instantiating executor instance"]
fn opcode_versionwasmer_experimental() {
    let world = ScenarioWorld::new()
        .executor_config(ExecutorConfig::Experimental)
        .gas_schedule(GasScheduleVersion::V8)
        .opcode_version(OpcodeVersion::V1_0);
    opcode_version_test(world);
}
