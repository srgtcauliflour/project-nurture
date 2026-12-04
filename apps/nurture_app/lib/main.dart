import 'dart:async';

import 'package:material_ui/material_ui.dart';

import 'src/companion_store.dart';
import 'src/rust_companion_store.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  runApp(ProjectNurtureApp(store: RustCompanionStore()));
}

class ProjectNurtureApp extends StatelessWidget {
  const ProjectNurtureApp({required this.store, super.key});

  final CompanionStore store;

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
      home: CompanionGate(store: store),
    );
  }
}

class CompanionGate extends StatefulWidget {
  const CompanionGate({required this.store, super.key});

  final CompanionStore store;

  @override
  State<CompanionGate> createState() => _CompanionGateState();
}

class _CompanionGateState extends State<CompanionGate> {
  CompanionProfile? _companion;
  String? _startupError;
  String? _birthError;
  bool _loading = true;
  bool _creating = false;

  @override
  void initState() {
    super.initState();
    _loadCompanion();
  }

  Future<void> _loadCompanion() async {
    setState(() {
      _loading = true;
      _startupError = null;
    });

    try {
      final companion = await widget.store.load();
      if (!mounted) return;
      setState(() {
        _companion = companion;
        _loading = false;
      });
    } catch (error) {
      if (!mounted) return;
      setState(() {
        _startupError = error.toString();
        _loading = false;
      });
    }
  }

  Future<void> _createCompanion(String name) async {
    setState(() {
      _creating = true;
      _birthError = null;
    });

    try {
      final companion = await widget.store.create(name);
      if (!mounted) return;
      setState(() {
        _companion = companion;
        _creating = false;
      });
    } catch (error) {
      if (!mounted) return;
      setState(() {
        _birthError = error.toString();
        _creating = false;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    if (_loading) {
      return const _StatusScreen(
        message: 'Preparing your companion’s home…',
        showProgress: true,
      );
    }

    if (_startupError != null) {
      return _StatusScreen(
        message: 'Project Nurture could not open its private companion store.',
        detail: _startupError,
        actionLabel: 'Try again',
        onAction: _loadCompanion,
      );
    }

    final companion = _companion;
    if (companion == null) {
      return BirthScreen(
        isCreating: _creating,
        error: _birthError,
        onBirth: _createCompanion,
      );
    }

    return CompanionHomeScreen(companion: companion);
  }
}

class BirthScreen extends StatefulWidget {
  const BirthScreen({
    required this.isCreating,
    required this.onBirth,
    this.error,
    super.key,
  });

  final bool isCreating;
  final String? error;
  final Future<void> Function(String name) onBirth;

  @override
  State<BirthScreen> createState() => _BirthScreenState();
}

class _BirthScreenState extends State<BirthScreen> {
  final _nameController = TextEditingController();
  bool _canCreate = false;

  @override
  void dispose() {
    _nameController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Project Nurture')),
      body: LayoutBuilder(
        builder: (context, constraints) => SingleChildScrollView(
          child: ConstrainedBox(
            constraints: BoxConstraints(minHeight: constraints.maxHeight),
            child: Center(
              child: ConstrainedBox(
                constraints: const BoxConstraints(maxWidth: 520),
                child: Padding(
                  padding: const EdgeInsets.all(24),
                  child: Column(
                    mainAxisAlignment: MainAxisAlignment.center,
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      const Icon(Icons.spa_rounded, size: 76),
                      const SizedBox(height: 24),
                      Text(
                        'Meet your new companion',
                        textAlign: TextAlign.center,
                        style: Theme.of(context).textTheme.headlineSmall,
                      ),
                      const SizedBox(height: 12),
                      const Text(
                        'Every great story starts somewhere. Give your companion '
                        'a name. Their personal memories will begin empty, and '
                        'they will grow through what you choose to teach them.',
                        textAlign: TextAlign.center,
                      ),
                      const SizedBox(height: 28),
                      TextField(
                        controller: _nameController,
                        maxLength: 32,
                        textCapitalization: TextCapitalization.words,
                        textInputAction: TextInputAction.done,
                        onChanged: (value) => setState(() {
                          _canCreate = value.trim().isNotEmpty;
                        }),
                        onSubmitted: (_) {
                          if (_canCreate && !widget.isCreating) {
                            unawaited(
                              widget.onBirth(_nameController.text.trim()),
                            );
                          }
                        },
                        decoration: const InputDecoration(
                          border: OutlineInputBorder(),
                          labelText: 'Companion name',
                          hintText: 'e.g. Moss',
                        ),
                      ),
                      if (widget.error != null) ...[
                        const SizedBox(height: 8),
                        Text(
                          widget.error!,
                          style: TextStyle(
                            color: Theme.of(context).colorScheme.error,
                          ),
                          textAlign: TextAlign.center,
                        ),
                      ],
                      const SizedBox(height: 12),
                      FilledButton(
                        onPressed: _canCreate && !widget.isCreating
                            ? () => widget.onBirth(_nameController.text.trim())
                            : null,
                        child: widget.isCreating
                            ? const SizedBox(
                                width: 20,
                                height: 20,
                                child: CircularProgressIndicator(
                                  strokeWidth: 2,
                                ),
                              )
                            : const Text('Begin their life'),
                      ),
                      const SizedBox(height: 12),
                      const Text(
                        'Your companion stays on this device. Nothing is sent '
                        'anywhere as part of birth.',
                        textAlign: TextAlign.center,
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class CompanionHomeScreen extends StatelessWidget {
  const CompanionHomeScreen({required this.companion, super.key});

  final CompanionProfile companion;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Project Nurture')),
      body: Center(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 520),
          child: Padding(
            padding: const EdgeInsets.all(24),
            child: Column(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                const Icon(Icons.spa_rounded, size: 88),
                const SizedBox(height: 24),
                Text(
                  'Hello, ${companion.name}',
                  textAlign: TextAlign.center,
                  style: Theme.of(context).textTheme.headlineMedium,
                ),
                const SizedBox(height: 12),
                const Text(
                  'Your story starts here. Every conversation and lesson '
                  'will help shape what you learn together.',
                  textAlign: TextAlign.center,
                ),
                const SizedBox(height: 24),
                Chip(label: Text('Life stage · ${companion.lifecycleStage}')),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _StatusScreen extends StatelessWidget {
  const _StatusScreen({
    required this.message,
    this.detail,
    this.showProgress = false,
    this.actionLabel,
    this.onAction,
  });

  final String message;
  final String? detail;
  final bool showProgress;
  final String? actionLabel;
  final VoidCallback? onAction;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Project Nurture')),
      body: Center(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              if (showProgress) const CircularProgressIndicator(),
              const SizedBox(height: 20),
              Text(message, textAlign: TextAlign.center),
              if (detail != null) ...[
                const SizedBox(height: 12),
                Text(
                  detail!,
                  textAlign: TextAlign.center,
                  style: Theme.of(context).textTheme.bodySmall,
                ),
              ],
              if (onAction != null) ...[
                const SizedBox(height: 20),
                FilledButton(onPressed: onAction, child: Text(actionLabel!)),
              ],
            ],
          ),
        ),
      ),
    );
  }
}
