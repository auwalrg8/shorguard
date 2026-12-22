/// Optional wallet-UX display levels returned by `displayJson`, following the Bitcoin Design
/// guide, "Quantum-ready wallet", section "Show exposure per coin".
///
/// A display level is not a BIP-362 level and not a risk score: show it next to the report's
/// `level`, never instead of it.
enum ShorguardDisplayLevel {
  /// `NEEDS_ATTENTION`: P2PK, bare multisig, a Taproot output the supplied data shows spent or
  /// reused, or a hash-committed output whose key or script was revealed.
  needsAttention('NEEDS_ATTENTION', 'Needs attention'),

  /// `INFORMATIONAL`: an unspent, unreused Taproot output. Show a neutral note, no warning.
  informational('INFORMATIONAL', 'Informational'),

  /// `NONE`: no public key on the blockchain yet (complete history), or `NOT_EXPOSED`.
  none('NONE', 'None'),

  /// `UNDETERMINED`: the BIP-362 level is `UNDETERMINED`, or the case is not covered.
  undetermined('UNDETERMINED', 'Undetermined');

  const ShorguardDisplayLevel(this.code, this.label);

  /// JSON code, as in the display report's `display_level`.
  final String code;

  /// Short label for a wallet UI.
  final String label;

  /// Parse a JSON code. An unknown or missing code is [undetermined] (fail closed).
  static ShorguardDisplayLevel fromCode(String? code) {
    for (final level in values) {
      if (level.code == code) return level;
    }
    return undetermined;
  }
}
