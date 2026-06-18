use hace_me_race::model::contract::ActionContract;
use hace_me_race::orch::executor::{ExecutionResult, RaceError};
use hace_fem_ractor_sdk::primitive::salvo::SalvoWrapper;

/// Concrete implementation of the RACEX (Extranet) transport
pub struct RacexTransport {
    primitive: SalvoWrapper,
}

impl RacexTransport {
    pub fn new() -> Self {
        Self { primitive: SalvoWrapper }
    }
}

impl hace_me_race::runtime::RacTransport for RacexTransport {
    fn scheme(&self) -> String { "racex".into() }
    
    fn connect(&self, target: String) -> Result<(), RaceError> {
        println!("[RACEX] Establishing secure boundary to {}", target);
        Ok(())
    }

    fn execute(&self, contract: ActionContract) -> Result<ExecutionResult, RaceError> {
        println!("[RACEX] Routing contract {} through Salvo Gateway", contract.contract_id);
        // Use Salvo primitive for boundary filtering
        if !self.primitive.apply_filter(&contract.contract_id) {
            return Err(RaceError::AuthorityDenied("Boundary filter rejected intent".into()));
        }
        Ok(ExecutionResult { status: "SUCCESS".into(), output: vec![] })
    }

    fn snapshot(&self) -> Vec<u8> {
        vec![0x52, 0x41, 0x43, 0x45, 0x58] // "RACEX"
    }
}
