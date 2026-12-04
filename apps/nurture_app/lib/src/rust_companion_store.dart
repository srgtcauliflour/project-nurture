import 'dart:io';

import 'package:nurture_app/src/companion_store.dart';
import 'package:path_provider/path_provider.dart';

import 'rust/api.dart' as rust_api;
import 'rust/frb_generated.dart';

/// Production store adapter. SQLite and companion identity remain in Rust.
class RustCompanionStore implements CompanionStore {
  bool _initialised = false;

  Future<void> _ensureInitialised() async {
    if (_initialised) return;

    await RustLib.init();
    final supportDirectory = await getApplicationSupportDirectory();
    final databaseDirectory = Directory(
      '${supportDirectory.path}/project_nurture',
    );
    await databaseDirectory.create(recursive: true);

    await rust_api.initialiseStore(
      databasePath: '${databaseDirectory.path}/companion.sqlite',
    );
    _initialised = true;
  }

  @override
  Future<CompanionProfile?> load() async {
    await _ensureInitialised();
    final companion = await rust_api.getCompanion();
    if (companion == null) return null;

    return CompanionProfile(
      id: companion.id,
      name: companion.name,
      bornAt: DateTime.fromMillisecondsSinceEpoch(
        companion.bornAtUnixSeconds.toInt() * 1000,
      ),
      lifecycleStage: companion.lifecycleStage,
    );
  }

  @override
  Future<CompanionProfile> create(String name) async {
    await _ensureInitialised();
    final companion = await rust_api.createCompanion(name: name);

    return CompanionProfile(
      id: companion.id,
      name: companion.name,
      bornAt: DateTime.fromMillisecondsSinceEpoch(
        companion.bornAtUnixSeconds.toInt() * 1000,
      ),
      lifecycleStage: companion.lifecycleStage,
    );
  }
}
