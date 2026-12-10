// Real output of the Shorguard CLI (crates/shorguard-cli), captured with:
//   cargo run -q -p shorguard-cli -- check bc1pveaamy78cq5hvl74zmfw52fxyjun3lh7lgt44j03ygx02zyk8lesgk06f6
// (exit code 1). The address is the Taproot output from SPEC.md §9.2, case M04.
// Re-capture it if the CLI's report format changes.

export const CLI_ADDRESS = 'bc1pveaamy78cq5hvl74zmfw52fxyjun3lh7lgt44j03ygx02zyk8lesgk06f6';
export const CLI_COMMAND = `shorguard check ${CLI_ADDRESS}`;

export const CLI_OUTPUT = `shorguard 0.1.0: public-key exposure report (offline)
Rules: BIP-362 draft v0.8.0 (draft, not published (bitcoin/bips PR #2294))
Network: bitcoin    Evaluated height: not given
Source: none (structural classification only)

Outputs: 1

[1] bc1pveaamy78cq5hvl74zmfw52fxyjun3lh7lgt44j03ygx02zyk8lesgk06f6
    type:     p2tr
    level:    EXPOSED_AT_REST    action: MIGRATE
    reason:   structural_public_key: the scriptPubKey itself contains a public key

Summary by level:
  EXPOSED_AT_REST      1
  EXPOSED_ON_SPEND     0
  NOT_EXPOSED          0  (the draft says no deployed output type qualifies)
  UNDETERMINED         0`;

/** The terminal shows the report down to the summary (the full output continues). */
export const CLI_LINES = CLI_OUTPUT.split('\n');
export const LEVEL_LINE = CLI_LINES.findIndex((l) => l.includes('level:'));
export const REASON_LINE = CLI_LINES.findIndex((l) => l.includes('reason:'));
