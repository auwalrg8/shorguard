//! Inputs: descriptors, addresses, outpoints and raw transactions.

use std::str::FromStr;

use bitcoin::base58;
use miniscript::descriptor::{Descriptor, DescriptorPublicKey};
use miniscript::ForEachKey;
use serde::{Deserialize, Serialize};

/// Bitcoin network, used only for address and descriptor decoding.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Network {
    /// Mainnet.
    #[default]
    Bitcoin,
    /// Testnet3 / testnet4.
    Testnet,
    /// Signet.
    Signet,
    /// Regtest.
    Regtest,
}

impl Network {
    /// Lower-case name as used in reports.
    pub fn as_str(self) -> &'static str {
        match self {
            Network::Bitcoin => "bitcoin",
            Network::Testnet => "testnet",
            Network::Signet => "signet",
            Network::Regtest => "regtest",
        }
    }
}

impl From<Network> for bitcoin::Network {
    fn from(n: Network) -> Self {
        match n {
            Network::Bitcoin => bitcoin::Network::Bitcoin,
            Network::Testnet => bitcoin::Network::Testnet,
            Network::Signet => bitcoin::Network::Signet,
            Network::Regtest => bitcoin::Network::Regtest,
        }
    }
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
    /// Derivation within the wallet, `"<chain>/<index>"` or `"<index>"`, if the output came from
    /// a descriptor.
    pub derivation: Option<String>,
}

/// A wallet descriptor or extended public key supplied by the user.
///
/// The core derives output scripts from it locally. It never sends, logs or stores it; the
/// `Debug` output is redacted.
#[derive(Clone, PartialEq, Eq)]
pub struct DescriptorInput {
    /// Descriptor string, e.g. `wpkh(xpub.../0/*)`, or an extended public key.
    pub descriptor: String,
    /// Network for address decoding.
    pub network: Network,
}

impl std::fmt::Debug for DescriptorInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DescriptorInput")
            .field("descriptor", &"<redacted>")
            .field("network", &self.network)
            .finish()
    }
}

/// Default number of indexes derived per chain from a ranged descriptor.
pub const DEFAULT_DESCRIPTOR_RANGE: u32 = 20;

/// Errors while reading inputs. Messages never contain descriptors or extended keys.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InputError {
    /// Parsing failed.
    #[error("invalid input: {0}")]
    Invalid(String),
    /// The feature is a stub.
    #[error("not implemented yet: {0}")]
    NotImplemented(&'static str),
}

/// Parse an address string (base58check or bech32/bech32m) into its `scriptPubKey`, checking that
/// it belongs to `network`. Witness v2 (P2MR) and other future witness versions decode too.
pub fn address_to_script(
    address: &str,
    network: Network,
) -> Result<bitcoin::ScriptBuf, InputError> {
    let unchecked = bitcoin::Address::from_str(address.trim())
        .map_err(|e| InputError::Invalid(format!("address: {e}")))?;
    let checked = unchecked.require_network(network.into()).map_err(|_| {
        InputError::Invalid(format!("address is not for network {}", network.as_str()))
    })?;
    Ok(checked.script_pubkey())
}

/// Decode a hex-encoded raw transaction. Malformed serializations (truncation, trailing bytes,
/// non-canonical sizes, a witness flag without witnesses) are rejected. Prevout scripts must be
/// supplied separately for evidence extraction.
pub fn parse_raw_tx(tx_hex: &str) -> Result<bitcoin::Transaction, InputError> {
    let bytes = hex::decode(tx_hex.trim())
        .map_err(|_| InputError::Invalid("transaction is not valid hex".into()))?;
    bitcoin::consensus::deserialize(&bytes)
        .map_err(|e| InputError::Invalid(format!("transaction: {e}")))
}

/// SLIP-132 version bytes of extended public keys, and the descriptor template each implies.
struct ExtendedKeyKind {
    version: [u8; 4],
    mainnet: bool,
    template: fn(&str) -> String,
}

const XPUB: [u8; 4] = [0x04, 0x88, 0xb2, 0x1e];
const TPUB: [u8; 4] = [0x04, 0x35, 0x87, 0xcf];

const EXTENDED_KEY_KINDS: &[ExtendedKeyKind] = &[
    // xpub / tpub: BIP 44 legacy, P2PKH.
    ExtendedKeyKind {
        version: XPUB,
        mainnet: true,
        template: |k| format!("pkh({k})"),
    },
    ExtendedKeyKind {
        version: TPUB,
        mainnet: false,
        template: |k| format!("pkh({k})"),
    },
    // ypub / upub: BIP 49, P2SH-P2WPKH.
    ExtendedKeyKind {
        version: [0x04, 0x9d, 0x7c, 0xb2],
        mainnet: true,
        template: |k| format!("sh(wpkh({k}))"),
    },
    ExtendedKeyKind {
        version: [0x04, 0x4a, 0x52, 0x62],
        mainnet: false,
        template: |k| format!("sh(wpkh({k}))"),
    },
    // zpub / vpub: BIP 84, P2WPKH.
    ExtendedKeyKind {
        version: [0x04, 0xb2, 0x47, 0x46],
        mainnet: true,
        template: |k| format!("wpkh({k})"),
    },
    ExtendedKeyKind {
        version: [0x04, 0x5f, 0x1c, 0xf6],
        mainnet: false,
        template: |k| format!("wpkh({k})"),
    },
];

/// Turn a bare extended public key into a descriptor over its receive and change chains
/// (`<0;1>/*`), using the script type its SLIP-132 prefix implies.
fn extended_key_to_descriptor(key: &str, network: Network) -> Result<String, InputError> {
    let mut data = base58::decode_check(key)
        .map_err(|_| InputError::Invalid("extended public key: bad base58check".into()))?;
    if data.len() != 78 {
        return Err(InputError::Invalid(
            "extended public key: wrong length".into(),
        ));
    }
    let kind = EXTENDED_KEY_KINDS
        .iter()
        .find(|k| data[..4] == k.version)
        .ok_or_else(|| {
            InputError::Invalid(
                "unsupported extended key version (only xpub/ypub/zpub/tpub/upub/vpub public keys are accepted)"
                    .into(),
            )
        })?;
    if kind.mainnet != (network == Network::Bitcoin) {
        return Err(InputError::Invalid(format!(
            "extended public key is not for network {}",
            network.as_str()
        )));
    }
    data[..4].copy_from_slice(if kind.mainnet { &XPUB } else { &TPUB });
    let normalized = base58::encode_check(&data);
    Ok((kind.template)(&format!("{normalized}/<0;1>/*")))
}

/// Derive output scripts from a descriptor or bare extended public key, locally.
///
/// - A multipath descriptor (`/<0;1>/*`) yields each chain; a bare `xpub`/`ypub`/`zpub` (and
///   testnet `tpub`/`upub`/`vpub`) becomes `pkh`/`sh(wpkh)`/`wpkh` over `<0;1>/*`.
/// - Ranged descriptors are derived for indexes `0..range` per chain; others yield one script.
/// - Private keys are refused. Error messages never echo the descriptor.
pub fn derive_descriptor_outputs(
    input: &DescriptorInput,
    range: u32,
) -> Result<Vec<OutputRef>, InputError> {
    let text = input.descriptor.trim();
    let lower = text.to_ascii_lowercase();
    if ["xprv", "tprv", "yprv", "zprv", "uprv", "vprv"]
        .iter()
        .any(|p| lower.contains(p))
    {
        return Err(InputError::Invalid(
            "private keys are not accepted; supply public descriptors or extended public keys only"
                .into(),
        ));
    }
    let descriptor_text = if text.contains('(') {
        text.to_string()
    } else {
        extended_key_to_descriptor(text, input.network)?
    };
    let descriptor =
        Descriptor::<DescriptorPublicKey>::from_str(&descriptor_text).map_err(|_| {
            InputError::Invalid(
                "descriptor could not be parsed (details withheld: descriptors are private)".into(),
            )
        })?;
    let want_main = input.network == Network::Bitcoin;
    let network_ok = descriptor.for_each_key(|k| match k {
        DescriptorPublicKey::XPub(x) => x.xkey.network.is_mainnet() == want_main,
        DescriptorPublicKey::MultiXPub(x) => x.xkey.network.is_mainnet() == want_main,
        DescriptorPublicKey::Single(_) => true,
    });
    if !network_ok {
        return Err(InputError::Invalid(format!(
            "descriptor keys are not for network {}",
            input.network.as_str()
        )));
    }
    let multipath = descriptor.is_multipath();
    let singles = descriptor
        .into_single_descriptors()
        .map_err(|_| InputError::Invalid("descriptor: invalid multipath expression".into()))?;
    let mut out = Vec::new();
    for (chain, single) in singles.iter().enumerate() {
        let indexes = if single.has_wildcard() {
            0..range
        } else {
            0..1
        };
        for index in indexes {
            let definite = single.at_derivation_index(index).map_err(|_| {
                InputError::Invalid(
                    "descriptor cannot be derived from public data (hardened wildcard?)".into(),
                )
            })?;
            let derivation = match (multipath, single.has_wildcard()) {
                (true, true) => Some(format!("{chain}/{index}")),
                (false, true) => Some(index.to_string()),
                (true, false) => Some(chain.to_string()),
                (false, false) => None,
            };
            out.push(OutputRef {
                script_pubkey: definite.script_pubkey().into_bytes(),
                outpoint: None,
                value_sat: None,
                derivation,
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mainnet_addresses() {
        let s = address_to_script("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", Network::Bitcoin).unwrap();
        assert_eq!(
            hex::encode(s.as_bytes()),
            "76a91462e907b15cbf27d5425399ebf6f0fb50ebb88f1888ac"
        );
        let s = address_to_script(
            "bc1pveaamy78cq5hvl74zmfw52fxyjun3lh7lgt44j03ygx02zyk8lesgk06f6",
            Network::Bitcoin,
        )
        .unwrap();
        assert_eq!(
            hex::encode(s.as_bytes()),
            "5120667bdd93c7c029767fd516d2ea292624b938fefefa175ac9f1220cf508963ff3"
        );
        let s = address_to_script(
            "bc1qhxu7w5hw9qdm6nsjvjkrkdz8ut4qs3ctcvetmq",
            Network::Bitcoin,
        )
        .unwrap();
        assert_eq!(
            hex::encode(s.as_bytes()),
            "0014b9b9e752ee281bbd4e1264ac3b3447e2ea08470b"
        );
    }

    #[test]
    fn network_mismatch_and_garbage() {
        assert!(address_to_script("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", Network::Testnet).is_err());
        assert!(address_to_script("not an address", Network::Bitcoin).is_err());
        // BIP 173 testnet P2WPKH vector.
        let s = address_to_script(
            "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx",
            Network::Testnet,
        )
        .unwrap();
        assert_eq!(
            hex::encode(s.as_bytes()),
            "0014751e76e8199196d454941c45d1b3a323f1433bd6"
        );
        assert!(address_to_script(
            "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx",
            Network::Signet
        )
        .is_ok());
        let wp = bitcoin::WitnessProgram::new(bitcoin::WitnessVersion::V0, &[0x75; 20]).unwrap();
        let regtest = bitcoin::Address::from_witness_program(wp, bitcoin::KnownHrp::Regtest);
        let regtest = regtest.to_string();
        assert!(regtest.starts_with("bcrt1q"));
        assert!(address_to_script(&regtest, Network::Regtest).is_ok());
        assert!(address_to_script(&regtest, Network::Testnet).is_err());
    }

    #[test]
    fn witness_v2_address_decodes_to_p2mr_shape() {
        // A bech32m witness v2, 32-byte program built locally.
        let program = [0x11u8; 32];
        let wp = bitcoin::WitnessProgram::new(bitcoin::WitnessVersion::V2, &program).unwrap();
        let addr = bitcoin::Address::from_witness_program(wp, bitcoin::KnownHrp::Mainnet);
        let s = address_to_script(&addr.to_string(), Network::Bitcoin).unwrap();
        assert_eq!(&s.as_bytes()[..2], &[0x52, 0x20]);
    }

    #[test]
    fn raw_tx_rejects_malformed() {
        assert!(parse_raw_tx("zz").is_err());
        assert!(parse_raw_tx("0100").is_err());
    }

    // BIP 32 test vector 1, chain m (public).
    const XPUB_M: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";

    #[test]
    fn bare_xpub_derives_receive_and_change() {
        let outs = derive_descriptor_outputs(
            &DescriptorInput {
                descriptor: XPUB_M.into(),
                network: Network::Bitcoin,
            },
            3,
        )
        .unwrap();
        assert_eq!(outs.len(), 6);
        assert_eq!(outs[0].derivation.as_deref(), Some("0/0"));
        assert_eq!(outs[5].derivation.as_deref(), Some("1/2"));
        assert!(outs.iter().all(|o| o.script_pubkey.len() == 25)); // P2PKH
    }

    #[test]
    fn descriptor_forms() {
        let d = format!("wpkh({XPUB_M}/0/*)");
        let outs = derive_descriptor_outputs(
            &DescriptorInput {
                descriptor: d,
                network: Network::Bitcoin,
            },
            DEFAULT_DESCRIPTOR_RANGE,
        )
        .unwrap();
        assert_eq!(outs.len(), 20);
        assert_eq!(outs[19].derivation.as_deref(), Some("19"));
        assert!(outs.iter().all(|o| o.script_pubkey[..2] == [0x00, 0x14]));

        let d = format!("tr({XPUB_M}/<0;1>/*)");
        let outs = derive_descriptor_outputs(
            &DescriptorInput {
                descriptor: d,
                network: Network::Bitcoin,
            },
            2,
        )
        .unwrap();
        assert_eq!(outs.len(), 4);
        assert!(outs.iter().all(|o| o.script_pubkey[..2] == [0x51, 0x20]));

        // Wrong network.
        let d = format!("wpkh({XPUB_M}/0/*)");
        assert!(derive_descriptor_outputs(
            &DescriptorInput {
                descriptor: d,
                network: Network::Testnet
            },
            1
        )
        .is_err());
    }

    #[test]
    fn descriptor_errors_do_not_echo_input() {
        let secretish = "wpkh(xpub-not-really-a-key/0/*)";
        let err = derive_descriptor_outputs(
            &DescriptorInput {
                descriptor: secretish.into(),
                network: Network::Bitcoin,
            },
            1,
        )
        .unwrap_err();
        assert!(!err.to_string().contains("not-really"));
        let dbg = format!(
            "{:?}",
            DescriptorInput {
                descriptor: secretish.into(),
                network: Network::Bitcoin
            }
        );
        assert!(!dbg.contains("not-really"));
        let err = derive_descriptor_outputs(
            &DescriptorInput {
                descriptor: "wpkh(xprv9s21ZrQH143K/0/*)".into(),
                network: Network::Bitcoin,
            },
            1,
        )
        .unwrap_err();
        assert!(err.to_string().contains("private keys are not accepted"));
    }
}
