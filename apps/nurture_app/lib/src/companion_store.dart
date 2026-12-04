class CompanionProfile {
  const CompanionProfile({
    required this.id,
    required this.name,
    required this.bornAt,
    required this.lifecycleStage,
  });

  final String id;
  final String name;
  final DateTime bornAt;
  final String lifecycleStage;
}

abstract interface class CompanionStore {
  Future<CompanionProfile?> load();

  Future<CompanionProfile> create(String name);
}
