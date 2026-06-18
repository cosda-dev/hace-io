use hace_me_race::model::contract::ActionContract;
use hace_me_race::orch::executor::{ExecutionResult, RaceError};

/// Concrete implementation of the RACI (Internal) transport
pub struct RaciTransport;

impl hace_me_race::runtime::RacTransport for RaciTransport {
    fn scheme(&self) -> String { "raci".into() }
    
    fn connect(&self, target: String) -> Result<(), RaceError> {
        println!("[RACI] Connecting to internal actor {}", target);
        Ok(())
    }

    fn execute(&self, contract: ActionContract) -> Result<ExecutionResult, RaceError> {
        println!("[RACI] Executing contract {} in-process", contract.contract_id);
        Ok(ExecutionResult { status: "SUCCESS".into(), output: vec![] })
    }

    fn snapshot(&self) -> Vec<u8> {
        vec![0x52, 0x41, 0x43, 0x49] // "RACI"
    }
}
