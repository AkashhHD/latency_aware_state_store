use std::time::Instant;
#[derive(Debug, Clone)]
pub enum Priority {
    Critical,
    Normal,
}
#[derive(Debug, Clone)]
pub enum RequestType {
    EnableTrading,
    DisableTrading,
    UpdateRiskLimit(u64),
    ActivateKillSwitch,
    BalanceQuery,
    ReportRequest,
}

#[derive(Debug, Clone)]    
pub struct Request {
    pub id:u64,
    pub priority:Priority,
    pub request_type: RequestType,
    pub created_at: Option<std::time::Instant>,
}