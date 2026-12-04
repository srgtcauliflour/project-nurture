import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:nurture_app/main.dart';
void main() {
 testWidgets('foundation screen explains the companion concept', (tester) async {
  await tester.pumpWidget(const ProjectNurtureApp());
  expect(find.text('Project Nurture'), findsOneWidget);
  expect(find.text('A new companion begins here'), findsOneWidget);
  expect(find.textContaining('personal memories will begin empty'), findsOneWidget);
 });
}
