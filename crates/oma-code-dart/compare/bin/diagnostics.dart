// What `dart analyze` says about every package of a repository, and which files it looks at. Plugins do not count: they
// are not a part of our answer, and it says so.
//
// dart run bin/diagnostics.dart <Dart SDK> <out.jsonl> <root>
//
// One line for a package: {"folder": path, "files": [path, …], "findings": [[file, start, end, severity, code, message],
// …]}. A package is a folder that `pub get` was run for, or a member of a workspace. The root is one in any case. The
// list of a package has what lies in packages inside of it, too. Without findings the command did not come to an end.
//
// With another SDK than the one that runs this there are no files, because its rules can be others than those of our
// library, and every folder with a `pubspec.yaml` is a package: before Dart 3.5 the command can overlook such a file
// that is not in the folder itself.
import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:analyzer/dart/analysis/analysis_context_collection.dart';

/// So many at a time: each can need 2 GB.
const atOnce = 3;

/// The command waits for ever after some failures of the analyzer.
const longest = Duration(minutes: 10);

Future<void> main(List<String> arguments) async {
  final [sdk, out, root] = arguments;
  final version = File('$sdk/version').readAsStringSync().trim();
  final isOurs = version == Platform.version.split(' ').first;
  final watch = Stopwatch()..start();
  final lines = File(out).openWrite();
  final folders = {root, ...packages(root, all: !isOurs)}.toList();
  Future<void> work() async {
    while (folders.isNotEmpty) {
      final folder = folders.removeLast();
      final findings = await findingsIn(folder, sdk, isOurs);
      lines.writeln(
        jsonEncode({
          'folder': folder,
          'files': isOurs ? filesIn(folder, sdk) : null,
          'findings': findings,
        }),
      );
      stderr.writeln(
        '${findings?.length} findings in $folder, ${watch.elapsed.inSeconds} s',
      );
    }
  }

  await Future.wait([for (var i = 0; i < atOnce; i++) work()]);
  await lines.close();
}

Iterable<String> packages(String root, {required bool all}) sync* {
  final listed = Process.runSync('git', [
    '-C',
    root,
    'ls-files',
    '-co',
    '--exclude-standard',
    'pubspec.yaml',
    '*/pubspec.yaml',
  ], stdoutEncoding: utf8);
  final isMember = RegExp('^resolution: *workspace', multiLine: true);
  for (final name in const LineSplitter().convert(listed.stdout as String)) {
    final pubspec = File('$root/$name');
    final folder = pubspec.parent.path;
    if (all ||
        File('$folder/.dart_tool/package_config.json').existsSync() ||
        isMember.hasMatch(pubspec.readAsStringSync())) {
      yield folder;
    }
  }
}

/// Those that are not left out, with every ending.
List<String> filesIn(String folder, String sdk) {
  final collection = AnalysisContextCollection(
    includedPaths: [folder],
    sdkPath: sdk,
  );
  return [
    for (final context in collection.contexts)
      ...context.contextRoot.analyzedFiles(),
  ];
}

Future<List<List<Object>>?> findingsIn(
  String folder,
  String sdk,
  bool isOurs,
) async {
  final command = await Process.start('$sdk/bin/dart', [
    // Older ones do not know these two.
    if (isOurs) '--suppress-analytics',
    'analyze',
    '--format=json',
    if (isOurs) '--no-plugins',
    folder,
  ]);
  final limit = Timer(longest, command.kill);
  final [said, failed] = await Future.wait([
    command.stdout.transform(utf8.decoder).join(),
    command.stderr.transform(utf8.decoder).join(),
  ]);
  limit.cancel();
  final lines = const LineSplitter().convert(said);
  // Older ones have no JSON for this.
  if (lines.contains('No issues found!')) return [];
  final json = lines.where((line) => line.startsWith('{"version":'));
  if (json.isEmpty) {
    stderr.writeln('no answer about $folder: $said$failed');
    return null;
  }
  final findings = (jsonDecode(json.single) as Map)['diagnostics'] as List;
  return [
    for (final one in findings)
      if (one case {
        'code': final String code,
        'severity': final String severity,
        'problemMessage': final String message,
        'location': {
          'file': final String file,
          'range': {
            'start': {'offset': final int start},
            'end': {'offset': final int end},
          },
        },
      })
        [file, start, end, severity, code, message],
  ];
}
