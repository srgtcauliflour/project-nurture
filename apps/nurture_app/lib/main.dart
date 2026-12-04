import 'package:material_ui/material_ui.dart';

void main() {
  runApp(const ProjectNurtureApp());
}

class ProjectNurtureApp extends StatelessWidget {
  const ProjectNurtureApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Project Nurture',
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(
          seedColor: const Color(0xFF7B8F72),
        ),
        useMaterial3: true,
      ),
      home: const NurtureHomePage(),
    );
  }
}

class NurtureHomePage extends StatelessWidget {
  const NurtureHomePage({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Project Nurture')),
      body: Center(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 520),
          child: const Padding(
            padding: EdgeInsets.all(24),
            child: Column(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                Icon(Icons.spa_rounded, size: 76),
                SizedBox(height: 20),
                Text(
                  'A new companion begins here',
                  textAlign: TextAlign.center,
                  style: TextStyle(
                    fontSize: 24,
                    fontWeight: FontWeight.w600,
                  ),
                ),
                SizedBox(height: 12),
                Text(
                  'Project Nurture is being built as a private, offline-first '
                  'companion. Its personal memories will begin empty, and it '
                  'will grow through what you teach it.',
                  textAlign: TextAlign.center,
                ),
                SizedBox(height: 20),
                Chip(
                  label: Text('Foundation milestone · In development'),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
