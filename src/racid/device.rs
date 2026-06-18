use hace_me_race::model::contract::ActionContract;
use hace_me_race::orch::executor::{ExecutionResult, RaceError};
use hace_fem_ractor_sdk::primitive::atum::AtumWrapper;

/// Concrete implementation of the RACID (In-Device) transport
pub struct RacidTransport {
    primitive: AtumWrapper,
}

impl RacidTransport {
    pub fn new() -> Self {
        Self { primitive: AtumWrapper }
    }
}

impl hace_me_race::runtime::RacTransport for RacidTransport {
    fn scheme(&self) -> String { "racid".into() }
    
    fn connect(&self, target: String) -> Result<(), RaceError> {
        println!("[RACID] Connecting to device actor {} via Shared Memory", target);
        Ok(())
    }

    fn execute(&self, contract: ActionContract) -> Result<ExecutionResult, RaceError> {
        println!("[RACID] Executing contract {} on device", contract.contract_id);
        // Use Atum primitive for local actor management
        self.primitive.spawn_actor(&contract.actor.id).map_err(|e| RaceError::ExecutionFailed(format!("{:?}", e)))?;
        Ok(ExecutionResult { status: "SUCCESS".into(), output: vec![] })
    }

    fn snapshot(&self) -> Vec<u8> {
        vec![0x52, 0x41, 0x43, 0x49, 0x44] // "RACID"
    }
}
