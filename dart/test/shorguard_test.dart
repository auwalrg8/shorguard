// Calls the generated bindings against the real native library.
//
// Build it first, from the repository root:
//   cargo build --release -p shorguard_dart
// then run `flutter test` in dart/. SHORGUARD_DART_LIB overrides the library path.
import 'dart:convert';
import 'dart:io';

import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated_io.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shorguard/shorguard.dart';

const genesisTx =
    '01000000010000000000000000000000000000000000000000000000000000000000000000ffffffff4d04ffff001d0104455468652054696d65732030332f4a616e2f32303039204368616e63656c6c6f72206f6e206272696e6b206f66207365636f6e64206261696c6f757420666f722062616e6b73ffffffff0100f2052a01000000434104678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5fac00000000';
const genesisKey =
    '04678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5f';
const genesisP2pkh = '1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa';
// BIP 32 test vector 1, chain m (public).
const xpub =
    'xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8';
const xprv =
    'xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi';

String nativeLibrary() {
  final fromEnv = Platform.environment['SHORGUARD_DART_LIB'];
  if (fromEnv != null && fromEnv.isNotEmpty) return fromEnv;
  final name = Platform.isWindows
      ? 'shorguard_dart.dll'
      : Platform.isMacOS
          ? 'libshorguard_dart.dylib'
          : 'libshorguard_dart.so';
  // The workspace target directory, relative to dart/.
  return '../target/release/$name';
}

Future<Map<String, dynamic>> classify(Map<String, dynamic> request) async =>
    jsonDecode(await classifyJson(requestJson: jsonEncode(request)))
        as Map<String, dynamic>;

Future<Map<String, dynamic>> display(Map<String, dynamic> request) async =>
    jsonDecode(await displayJson(requestJson: jsonEncode(request)))
        as Map<String, dynamic>;

ShorguardDisplayLevel levelOf(Map<String, dynamic> d, int i) =>
    ShorguardDisplayLevel.fromCode(d['outputs'][i]['display_level'] as String);

void main() {
  test('display level codes and labels (pure Dart)', () {
    for (final level in ShorguardDisplayLevel.values) {
      expect(ShorguardDisplayLevel.fromCode(level.code), level);
    }
    expect(ShorguardDisplayLevel.needsAttention.label, 'Needs attention');
    expect(ShorguardDisplayLevel.informational.label, 'Informational');
    expect(ShorguardDisplayLevel.none.label, 'None');
    expect(ShorguardDisplayLevel.undetermined.label, 'Undetermined');
    // Unknown codes fail closed.
    expect(ShorguardDisplayLevel.fromCode('EXPOSED_AT_REST'),
        ShorguardDisplayLevel.undetermined);
    expect(ShorguardDisplayLevel.fromCode(null),
        ShorguardDisplayLevel.undetermined);
  });

  setUpAll(() async {
    await RustLib.init(externalLibrary: ExternalLibrary.open(nativeLibrary()));
  });

  test('core version matches the report', () async {
    final version = await coreVersion();
    expect(version, isNotEmpty);
    final report = await classify({});
    expect(report['tool']['version'], version);
    expect(report['schema_version'], '0.1.0');
    expect(report['outputs'], isEmpty);
  });

  test('levels', () async {
    var r = await classify({
      'raw_txs': [genesisTx]
    });
    expect(r['outputs'][0]['output_type'], 'p2pk');
    expect(r['outputs'][0]['level'], 'EXPOSED_AT_REST');

    r = await classify({
      'addresses': [genesisP2pkh]
    });
    expect(r['outputs'][0]['level'], 'UNDETERMINED');

    r = await classify({
      'addresses': [genesisP2pkh],
      'evidence': {
        'published_keys': [genesisKey]
      },
    });
    expect(r['outputs'][0]['level'], 'EXPOSED_AT_REST');
    expect(r['summary']['by_level']['EXPOSED_AT_REST']['count'], 1);
  });

  test('invalid JSON throws', () async {
    for (final bad in ['', 'not json', '[]', '{"adresses": []}']) {
      await expectLater(classifyJson(requestJson: bad), throwsA(anything),
          reason: bad);
    }
  });

  test('private keys are refused and not echoed', () async {
    Object? error;
    try {
      await classifyJson(
          requestJson: jsonEncode({
        'descriptors': ['wpkh($xprv/0/*)']
      }));
    } catch (e) {
      error = e;
    }
    expect(error, isNotNull);
    expect(error.toString(), isNot(contains(xprv.substring(4, 20))));
  });

  test('wallet-UX display mapping', () async {
    final taproot = {
      'descriptors': ['tr($xpub/0/*)'],
      'descriptor_range': 1,
    };
    final request = {
      'addresses': [genesisP2pkh],
      'raw_txs': [genesisTx],
      ...taproot,
    };
    final d = await display(request);
    final r = await classify(request);
    final outputs = d['outputs'] as List;
    expect(outputs.length, (r['outputs'] as List).length);
    for (var i = 0; i < outputs.length; i++) {
      expect(outputs[i]['index'], i);
      expect(outputs[i]['level'], r['outputs'][i]['level']);
      expect(outputs[i]['output_type'], r['outputs'][i]['output_type']);
    }
    // Order: addresses, descriptors, raw transactions. The P2PKH of the genesis key (published
    // by the genesis P2PK output), an unspent Taproot output, and the P2PK itself.
    expect(outputs[0]['output_type'], 'p2pkh');
    expect(levelOf(d, 0), ShorguardDisplayLevel.needsAttention);
    expect(outputs[1]['output_type'], 'p2tr');
    expect(outputs[1]['level'], 'EXPOSED_AT_REST');
    expect(levelOf(d, 1), ShorguardDisplayLevel.informational);
    expect(outputs[1]['label'], 'Informational');
    expect(outputs[1]['note'], contains('nothing you need to do right now'));
    expect(outputs[2]['output_type'], 'p2pk');
    expect(levelOf(d, 2), ShorguardDisplayLevel.needsAttention);
    expect(d['summary'], {
      'NEEDS_ATTENTION': 2,
      'INFORMATIONAL': 1,
      'NONE': 0,
      'UNDETERMINED': 0,
    });
    expect(d['source'], contains('Bitcoin Design'));
    expect(d['disclaimer'], contains('not a risk score'));
    // The report itself carries no display fields.
    expect((r['outputs'][0] as Map).containsKey('display_level'), isFalse);

    // A spent Taproot output needs attention.
    final spk = outputs[1]['script_pubkey'] as String;
    final spent = await display({
      ...taproot,
      'evidence': {
        'own_spend_counts': {spk: 1}
      },
    });
    expect(levelOf(spent, 0), ShorguardDisplayLevel.needsAttention);
    expect(spent['outputs'][0]['taproot_spent_or_reused'], isTrue);

    // Hash-committed: no history -> Undetermined (never None); complete -> None.
    var p = await display({
      'addresses': [genesisP2pkh]
    });
    expect(levelOf(p, 0), ShorguardDisplayLevel.undetermined);
    p = await display({
      'addresses': [genesisP2pkh],
      'evidence': {'complete': true},
    });
    expect(p['outputs'][0]['level'], 'EXPOSED_ON_SPEND');
    expect(levelOf(p, 0), ShorguardDisplayLevel.none);
  });

  test('displayJson rejects invalid requests', () async {
    for (final bad in ['', '[]', '{"adresses": []}']) {
      await expectLater(displayJson(requestJson: bad), throwsA(anything),
          reason: bad);
    }
  });
}
