use axum::{
    extract::{Query, State},
    Json,
};
use std::collections::HashMap;

use crate::api::model::intel::transaction::*;
use crate::AppState;

#[derive(serde::Deserialize)]
pub struct TransactionQuery {
    pub proto: String,
    pub hash: String,
}

pub async fn get_transaction_intel(
    State(_state): State<AppState>,
    Query(_query): Query<TransactionQuery>,
) -> Json<ApiResponse<TransactionData>> {

    let mut tokens_mapping = HashMap::new();
    tokens_mapping.insert(
        "ETH".to_string(),
        TokenMetadata {
            decimals: 18,
            logo: "https://s3-us-west-2.amazonaws.com/public.anchainai/bei/logo/eth/ethereum.png".to_string(),
            name: "Ether".to_string(),
            price: 3141.0,
            price_tx: -1,
            symbol: "ETH".to_string(),
        },
    );

    let data = TransactionData {
        addresses_mapping: HashMap::new(),
        blockno: 23_171_040,
        fee: 0.0,
        inputs: vec![
            TxIO {
                address: "0xf5805139d6c8d272f8e165a4691d1068f3abae8b".to_string(),
                value: 0.0012,
            }
        ],
        internal_transactions: vec![
            InternalTransaction {
                sender: "0xf5805139d6c8d272f8e165a4691d1068f3abae8b".to_string(),
                receiver: "0x38922309939a9d6d9535d7eb70971ee069de2fa6".to_string(),
                token: "ETH".to_string(),
                value: 0.00116234973018367,
            }
        ],
        outputs: vec![
            TxIO {
                address: "0x38922309939a9d6d9535d7eb70971ee069de2fa6".to_string(),
                value: 0.0012,
            }
        ],
        timestamp: 1_755_557_387,
        token_transfers: vec![],
        tokens_mapping,
        total_inputs: 0.0012,
        total_outputs: 0.0012,
        transaction_actions: vec![],
    };

    Json(ApiResponse {
        status: 200,
        err_msg: "".to_string(),
        data,
    })
}