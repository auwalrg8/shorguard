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

void main() {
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
}
