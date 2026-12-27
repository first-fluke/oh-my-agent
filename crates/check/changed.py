"""Which questions does a change need? An answer depends on the crate of its language and on what all languages share."""
import json

LANGUAGES = {"ts": "TypeScript", "py": "Python", "dart": "Dart"}
CRATES = {"crates/oma-code-typescript/": "ts", "crates/oma-code-python/": "py", "crates/oma-code-ty/": "py", "crates/oma-code-dart/": "dart"}
WORKFLOW = ".github/workflows/code-tool-known.yml"
ELSEWHERE = "crates/check/elsewhere"  # Its files measure something else and ask none of the known questions.


def languages(files):
    """All of them when one of the files is shared, and when nobody knows what has changed. Markdown changes no answer, and neither does the other measure."""
    found = set()
    for file in files:
        if file == WORKFLOW or file.startswith("crates/") and not file.endswith(".md") and not file.startswith(ELSEWHERE):
            found.add(next((language for crate, language in CRATES.items() if file.startswith(crate)), "shared"))
    return [language for language in LANGUAGES if not found or "shared" in found or language in found]


def outputs(files, questions):
    """What the workflow asks, and a name for its last job that says what nobody has asked"""
    asked = languages(files)
    repositories = sorted({question["repo"] for question in questions if question["lang"] in asked})
    words = [", ".join(name for language, name in LANGUAGES.items() if (language in asked) == is_asked) for is_asked in (True, False)]
    name = "Only {}, not asked: {}".format(*words) if words[1] else "All together"
    return f"languages={','.join(asked)}\nrepositories={json.dumps(repositories)}\nname={name}"
