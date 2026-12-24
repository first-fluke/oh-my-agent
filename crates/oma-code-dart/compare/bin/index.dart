// What every name of a repository means, as the Dart analyzer records it for its own search.
//
// dart run bin/index.dart <Dart SDK> <out.jsonl> <root>
//
// One line for a file: {"file": path, "library": the file that its library begins with, "project": number, "errors":
// number, "uses": [[start, length, kind, file, top level, member, parameter], …]}. Then one for a project: {"project":
// number, "classes": [[file, name, [[file, name] of everything above it, …]], …]} with the classes that have to do with
// the repository. Two projects can take the same package from different places.
//
// It uses libraries of the analyzer that are not public, so its version is fixed in pubspec.lock.
import 'dart:convert';
import 'dart:io';

import 'package:analyzer/dart/analysis/analysis_context.dart';
import 'package:analyzer/dart/analysis/analysis_context_collection.dart';
import 'package:analyzer/dart/analysis/results.dart';
import 'package:analyzer/dart/element/element.dart';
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
  final reached = [for (final _ in collection.contexts) <LibraryElement>{}];
  var files = 0, uses = 0, errors = 0;
  for (final file in dartFiles(root)) {
    final context = contextOf(file, collection.contexts);
    final result = await context.currentSession.getResolvedUnit(file);
    if (result is! ResolvedUnitResult) {
      stderr.writeln('not resolved: $file: $result');
      continue;
    }
    final project = collection.contexts.indexOf(context);
    reach(result.libraryElement, reached[project]);
    final rows = usesOf(result);
    final wrong = result.diagnostics
        .where((one) => one.severity == Severity.error)
        .length;
    lines.writeln(
      jsonEncode({
        'file': file,
        'library': result.libraryElement.firstFragment.source.fullName,
        'project': project,
        'errors': wrong,
        'uses': rows,
      }),
    );
    files++;
    uses += rows.length;
    errors += wrong;
  }
  for (final (project, libraries) in reached.indexed) {
    final classes = classesOf(libraries, root);
    lines.writeln(jsonEncode({'project': project, 'classes': classes}));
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

/// Adds a library with everything that it imports and exports.
void reach(LibraryElement library, Set<LibraryElement> reached) {
  final waiting = [library];
  while (waiting.isNotEmpty) {
    final one = waiting.removeLast();
    if (one.isInSdk || !reached.add(one)) continue;
    waiting.addAll(one.exportedLibraries);
    for (final fragment in one.fragments) {
      waiting.addAll(fragment.importedLibraries);
    }
  }
}

/// What stands above each class. Extension types are left out: nothing overrides what they have.
List<List<Object?>> classesOf(Set<LibraryElement> libraries, String root) {
  String file(InterfaceElement one) =>
      one.firstFragment.libraryFragment.source.fullName;
  final rows = <List<Object?>>[];
  for (final library in libraries) {
    for (final InterfaceElement one in [
      ...library.classes,
      ...library.enums,
      ...library.mixins,
    ]) {
      // A template is no Dart, and its classes can be without a name.
      if (one.name == null) continue;
      final above = [
        for (final type in one.allSupertypes)
          if (type.element.name != null) type.element,
      ];
      if ([one, ...above].any((one) => file(one).startsWith('$root/'))) {
        final names = [
          for (final one in above) [file(one), one.name],
        ];
        rows.add([file(one), one.name, names]);
      }
    }
  }
  return rows;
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
