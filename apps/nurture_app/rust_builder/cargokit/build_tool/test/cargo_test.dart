import 'package:build_tool/src/cargo.dart';
import 'package:test/test.dart';

void main() {
  group('CrateInfo', () {
    test('keeps Cargo package selector and normalises library artifact name',
        () {
      final info = CrateInfo.parseManifest('''
[package]
name = "nurture-api"
''');

      expect(info.packageName, 'nurture-api');
      expect(info.libraryName, 'nurture_api');
    });

    test('leaves package names without hyphens unchanged', () {
      final info = CrateInfo.parseManifest('''
[package]
name = "nurture_api"
''');

      expect(info.packageName, 'nurture_api');
      expect(info.libraryName, 'nurture_api');
    });
  });
}
