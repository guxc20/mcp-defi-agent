//! MCP DeFi Agent Library
//! 
//! 提供 DeFi 操作的核心功能

pub mod config;
pub mod error;
pub mod ethereum;
pub mod tools;

// 重新导出常用类型
pub use config::Config;
pub use error::{DeFiError, Result};
pub use ethereum::EthereumClient;

