/// Offline Bitcoin public-key exposure classification (draft BIP-362 levels), backed by the
/// shorguard Rust core through flutter_rust_bridge.
///
/// Call `await RustLib.init()` once, then `classifyJson(requestJson: ...)` with a
/// `ReportRequest` JSON string. It returns the report JSON (schema/report-0.1.0.json). An
/// invalid request throws, carrying the error message. Nothing is sent over the network.
library;

export 'src/rust/api.dart';
export 'src/rust/frb_generated.dart' show RustLib;
