pub mod model;
pub mod crud;
pub mod service;
pub mod schema;
pub mod controller;
pub mod routes;

pub use model::{Contract, NewContract, UpdateContract};
pub use crud::ContractRepository;
pub use service::ContractService;
pub use schema::{ContractResponse, ContractsQuery, ContractsResponse};
