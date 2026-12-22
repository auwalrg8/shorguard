/// Offline Bitcoin public-key exposure classification (draft BIP-362 levels), backed by the
/// shorguard Rust core through flutter_rust_bridge.
///
/// Call `await RustLib.init()` once, then `classifyJson(requestJson: ...)` with a
/// `ReportRequest` JSON string. It returns the report JSON (schema/report-0.1.0.json). An
/// invalid request throws, carrying the error message. Nothing is sent over the network.
///
/// Optionally, `displayJson(requestJson: ...)` takes the same request and returns wallet-UX
/// display labels (Bitcoin Design "Quantum-ready wallet" guide), one per report output in the
/// same order; [ShorguardDisplayLevel] parses their codes. They are not BIP-362 levels and not a
/// risk score, and the report is unchanged.
library;

export 'src/display.dart';
export 'src/rust/api.dart';
export 'src/rust/frb_generated.dart' show RustLib;
