// What every name of a repository means, as the Dart analyzer records it for its own search.
//
// dart run bin/index.dart <Dart SDK> <out.jsonl> <root>
//
// One line for a file: {"file": path, "errors": number, "uses": [[start, length, kind, file, top level, member,
// parameter], …]}.
//
// It uses libraries of the analyzer that are not public, so its version is fixed in pubspec.lock.
import 'dart:convert';
import 'dart:io';

import 'package:analyzer/dart/analysis/analysis_context.dart';
import 'package:analyzer/dart/analysis/analysis_context_collection.dart';
import 'package:analyzer/dart/analysis/results.dart';
import 'package:analyzer/diagnostic/diagnostic.dart';
import 'package:analyzer/src/dart/analysis/index.dart';
import 'package:analyzer/src/summary/idl.dart';

Future<void> main(List<String> arguments) async {
  final [sdk, out, root] = arguments;
  final watch = Stopwatch()..start();
  final lines = File(out).openWrite();
  final collection = AnalysisContextCollection(
    includedPaths: [root],
    sdkPath: sdk,
  );
  var files = 0, uses = 0, errors = 0;
  for (final file in dartFiles(root)) {
    final context = contextOf(file, collection.contexts);
    final result = await context.currentSession.getResolvedUnit(file);
    if (result is! ResolvedUnitResult) {
      stderr.writeln('not resolved: $file: $result');
      continue;
    }
    final rows = usesOf(result);
    final wrong = result.diagnostics
        .where((one) => one.severity == Severity.error)
        .length;
    lines.writeln(jsonEncode({'file': file, 'errors': wrong, 'uses': rows}));
    files++;
    uses += rows.length;
    errors += wrong;
  }
  await lines.close();
  stderr.writeln(
    '$files files, $uses uses, $errors errors, ${watch.elapsed.inSeconds} s, ${ProcessInfo.maxRss >> 20} MB',
  );
}

/// The nearest one above a file. Not `contextFor`: it refuses a file that analysis_options.yaml excludes, and such a file
/// uses names like any other.
AnalysisContext contextOf(String file, List<AnalysisContext> contexts) {
  var length = -1;
  late AnalysisContext nearest;
  for (final context in contexts) {
    final root = context.contextRoot.root.path;
    if (file.startsWith('$root/') && root.length > length) {
      length = root.length;
      nearest = context;
    }
  }
  return nearest;
}

List<String> dartFiles(String root) {
  final listed = Process.runSync('git', [
    '-C',
    root,
    'ls-files',
    '-co',
    '--exclude-standard',
    '*.dart',
  ], stdoutEncoding: utf8);
  return [
    for (final name in const LineSplitter().convert(listed.stdout as String))
      '$root/$name',
  ];
}

List<List<Object?>> usesOf(ResolvedUnitResult result) {
  final index = AnalysisDriverUnitIndex.fromBuffer(
    indexUnit(result.unit).toBuffer(),
  );
  String? text(int id) => id == index.nullStringId ? null : index.strings[id];
  return [
    for (final (at, element) in index.usedElements.indexed)
      [
        index.usedElementOffsets[at],
        index.usedElementLengths[at],
        index.usedElementKinds[at].name,
        text(index.unitUnitPaths[index.elementUnits[element]]),
        text(index.elementNameUnitMemberIds[element]),
        text(index.elementNameClassMemberIds[element]),
        text(index.elementNameParameterIds[element]),
      ],
  ];
}
