use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub status: u16,
    pub err_msg: String,
    pub data: T,
}

#[derive(Serialize)]
pub struct TransactionData {
    pub addresses_mapping: HashMap<String, String>,
    pub blockno: u64,
    pub fee: f64,
    pub inputs: Vec<TxIO>,
    pub internal_transactions: Vec<InternalTransaction>,
    pub outputs: Vec<TxIO>,
    pub timestamp: u64,
    pub token_transfers: Vec<TokenTransfer>,
    pub tokens_mapping: HashMap<String, TokenMetadata>,
    pub total_inputs: f64,
    pub total_outputs: f64,
    pub transaction_actions: Vec<TransactionAction>,
}

#[derive(Serialize)]
pub struct TxIO {
    pub address: String,
    pub value: f64,
}

#[derive(Serialize)]
pub struct InternalTransaction {
    pub receiver: String,
    pub sender: String,
    pub token: String,
    pub value: f64,
}

#[derive(Serialize)]
pub struct TokenMetadata {
    pub decimals: u8,
    pub logo: String,
    pub name: String,
    pub price: f64,
    pub price_tx: i64,
    pub symbol: String,
}

#[derive(Serialize)]
pub struct TokenTransfer {
    // Keep empty for now; future-proof
}

#[derive(Serialize)]
pub struct TransactionAction {
    // Future AI-generated actions
}