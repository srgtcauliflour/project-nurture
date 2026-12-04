import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:nurture_app/main.dart';
import 'package:nurture_app/src/companion_store.dart';

class FakeCompanionStore implements CompanionStore {
  CompanionProfile? companion;

  @override
  Future<CompanionProfile?> load() async => companion;

  @override
  Future<CompanionProfile> create(String name) async {
    if (companion != null) {
      throw StateError('A companion already exists on this installation.');
    }

    companion = CompanionProfile(
      id: 'test-companion',
      name: name,
      bornAt: DateTime.utc(2026),
      lifecycleStage: 'infant',
    );
    return companion!;
  }
}

void main() {
  testWidgets('first launch presents the companion birth screen', (tester) async {
    final store = FakeCompanionStore();
    await tester.pumpWidget(ProjectNurtureApp(store: store));
    await tester.pumpAndSettle();

    expect(find.text('Meet your new companion'), findsOneWidget);
    expect(find.text('Begin their life'), findsOneWidget);
    expect(find.textContaining('personal memories will begin empty'), findsOneWidget);
  });

  testWidgets('birth creates one companion and opens their home', (tester) async {
    final store = FakeCompanionStore();
    await tester.pumpWidget(ProjectNurtureApp(store: store));
    await tester.pumpAndSettle();

    await tester.enterText(find.byType(TextField), 'Moss');
    await tester.pump();
    await tester.ensureVisible(find.byType(FilledButton));
    final birthButton = tester.widget<FilledButton>(find.byType(FilledButton));
    expect(birthButton.onPressed, isNotNull);
    await tester.tap(find.byType(FilledButton));
    await tester.pumpAndSettle();

    expect(store.companion?.name, 'Moss');
    expect(find.text('Hello, Moss'), findsOneWidget);
    expect(find.text('Life stage · infant'), findsOneWidget);
  });

  testWidgets('existing companion is restored instead of showing birth', (tester) async {
    final store = FakeCompanionStore()
      ..companion = CompanionProfile(
        id: 'existing',
        name: 'Clover',
        bornAt: DateTime.utc(2026),
        lifecycleStage: 'infant',
      );

    await tester.pumpWidget(ProjectNurtureApp(store: store));
    await tester.pumpAndSettle();

    expect(find.text('Hello, Clover'), findsOneWidget);
    expect(find.text('Meet your new companion'), findsNothing);
  });

  testWidgets('blank companion names cannot be submitted', (tester) async {
    final store = FakeCompanionStore();
    await tester.pumpWidget(ProjectNurtureApp(store: store));
    await tester.pumpAndSettle();

    final button = tester.widget<FilledButton>(find.byType(FilledButton));
    expect(button.onPressed, isNull);
  });
}
