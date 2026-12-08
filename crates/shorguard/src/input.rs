//! Inputs: descriptors, addresses, outpoints and raw transactions.

use serde::{Deserialize, Serialize};

/// Bitcoin network, used only for address and descriptor decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Network {
    /// Mainnet.
    Bitcoin,
    /// Testnet3 / testnet4.
    Testnet,
    /// Signet.
    Signet,
    /// Regtest.
    Regtest,
}

/// A transaction output reference (`txid:vout`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OutPoint {
    /// Transaction id in display (big-endian hex) order.
    pub txid: String,
    /// Output index.
    pub vout: u32,
}

/// One output to classify.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputRef {
    /// The `scriptPubKey` bytes.
    pub script_pubkey: Vec<u8>,
    /// Outpoint, if known.
    pub outpoint: Option<OutPoint>,
    /// Value in satoshis, if known. Used only for totals in the report.
    pub value_sat: Option<u64>,
    /// Derivation path within the wallet, if the output came from a descriptor.
    pub derivation: Option<String>,
}

/// A wallet descriptor or extended public key supplied by the user.
///
/// The core derives output scripts from it locally. It never sends it anywhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescriptorInput {
    /// Descriptor string, e.g. `wpkh(xpub.../0/*)`, or an extended public key.
    pub descriptor: String,
    /// Network for address decoding.
    pub network: Network,
}

/// Errors while reading inputs.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InputError {
    /// Parsing failed.
    #[error("invalid input: {0}")]
    Invalid(String),
    /// The feature is a stub.
    #[error("not implemented yet: {0}")]
    NotImplemented(&'static str),
}

/// Parse an address string into its `scriptPubKey`.
pub fn address_to_script(address: &str, network: Network) -> Result<bitcoin::ScriptBuf, InputError> {
    let _ = (address, network);
    Err(InputError::NotImplemented("address_to_script"))
}

/// Decode a hex-encoded raw transaction. Prevout scripts must be supplied separately for
/// evidence extraction.
pub fn parse_raw_tx(tx_hex: &str) -> Result<bitcoin::Transaction, InputError> {
    let _ = tx_hex;
    Err(InputError::NotImplemented("parse_raw_tx"))
}
