/**
 * Python test-smell detector, run as `python -I - <root> <file>...` with this
 * source on stdin. Standard library only (`ast`), Python 3.8+, and it never
 * imports or executes the files it reads.
 *
 * Kept as a string so the single-file CLI bundle carries it. The source must
 * not contain a backtick or a dollar-brace sequence (String.raw template), and
 * stays ASCII-only: the interpreter decodes stdin with the host locale, so
 * non-English smoke phrases are written as \u escapes inside the regex.
 *
 * TS001  no assertion: no assert, pytest.raises/warns/fail, unittest
 *        assert* method, mock assert_* call, raise, or asserting helper.
 * TS002  conditional-only assertions: every assertion sits under
 *        if/for/while/except, so a falsy branch or an empty loop skips them.
 * TS003  swallowed exception: an except handler (or contextlib.suppress)
 *        that neither re-raises, asserts nor fails.
 * TS004  always-off test: unconditional skip, skipif on a truthy constant,
 *        or xfail without strict=True (unless xfail_strict is configured).
 * TS005  tautology: every operand of an assertion is a literal, a name bound
 *        only to literals, or a mock's own configured value.
 *
 * A test that only checks "this runs without raising" says so in its name
 * (smoke / does_not_raise), docstring, or a comment in its body. Any other
 * deliberate exception takes `# test-smell: ignore[TS00N] <reason>` on the
 * reported line, the def line, or a comment opening the test body.
 */
export const PYTHON_TEST_SMELLS_SCRIPT = String.raw`
import ast
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

MESSAGES = {
    "TS001": "no assertion",
    "TS002": "assertions only run under if/for/while/except",
    "TS003": "exception swallowed: the test passes whether or not it raises",
    "TS004": "test is always skipped or its failure is ignored",
    "TS005": "tautological assertion: no production value reaches it",
}

IGNORE = re.compile(r"#\s*test-smell:\s*ignore\[([A-Z0-9, ]+)\]")
SMOKE_NAME = re.compile(r"smoke|does_not_raise|doesnt_raise|not_raise|never_raise|no_error|no_exception")
SMOKE_DOC = re.compile(
    r"\bsmoke(?:[- ]test)?\b|\b(must|does|should|will|can) ?(not|n't) raise|\bnever raises?\b"
    r"|\bwithout raising\b|\bno exception\b"
    r"|\uc608\uc678 \uc5c6\uc774|\uc608\uc678 \uc5c6\uc74c|\uc608\uc678\ub97c? (\ub358\uc9c0\uc9c0|\ub0b4\uc9c0) \uc54a",
    re.IGNORECASE,
)
HELPER_NAME = re.compile(r"^(_+(assert|check|expect|verify|ensure|require)|assert|expect|verify)")
CAPWORDS = re.compile(r"^_?[A-Z][a-z0-9]+[A-Za-z0-9]*$")
XFAIL_STRICT = re.compile(r"^\s*xfail_strict\s*=\s*[\"']?true", re.IGNORECASE | re.MULTILINE)

RAISES_CTX = {
    "raises", "warns", "deprecated_call", "assertRaises", "assertRaisesRegex",
    "assertWarns", "assertWarnsRegex", "assertLogs", "assertNoLogs",
}
FAIL_RECEIVERS = {"pytest", "self"}
SKIP_CALLS = {"skip", "xfail", "importorskip", "skipTest"}
MOCK_FACTORIES = {
    "Mock", "MagicMock", "AsyncMock", "NonCallableMock", "NonCallableMagicMock",
    "create_autospec", "PropertyMock",
}
PATCHERS = {
    (None, "patch"), ("mock", "patch"), ("mocker", "patch"),
    ("patch", "object"), ("patch", "dict"), ("patch", "multiple"),
}
MOCK_STATE = {
    "called", "call_count", "call_args", "call_args_list", "mock_calls",
    "method_calls", "await_count", "await_args", "await_args_list", "awaited",
}
MOCK_CONFIG = {"return_value", "side_effect"}
PURE_BUILTINS = {
    "len", "str", "int", "float", "bool", "list", "dict", "set", "tuple",
    "frozenset", "sorted", "sum", "min", "max", "abs", "round", "repr", "any",
    "all", "type", "bytes", "range",
}
WRAPPERS = {
    "enumerate", "zip", "sorted", "reversed", "list", "tuple", "set",
    "frozenset", "dict", "iter", "permutations", "product", "chain",
}
CLEANUP_EXC = {
    "CancelledError", "TimeoutError", "StopAsyncIteration", "ProcessLookupError",
    "FileNotFoundError", "GeneratorExit",
}

FUNCS = (ast.FunctionDef, ast.AsyncFunctionDef)
SCOPES = (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef, ast.Lambda)
WITHS = (ast.With, ast.AsyncWith)
FORS = (ast.For, ast.AsyncFor)
TRIES = tuple(t for t in (ast.Try, getattr(ast, "TryStar", None)) if t is not None)
MATCH = getattr(ast, "Match", None)


# -- AST helpers ---------------------------------------------------------------


def callee(node):
    """(receiver name or None, final attribute/function name)."""
    f = node.func
    if isinstance(f, ast.Attribute):
        base = f.value
        if isinstance(base, ast.Name):
            recv = base.id
        elif isinstance(base, ast.Attribute):
            recv = base.attr
        else:
            recv = "<expr>"
        return recv, f.attr
    if isinstance(f, ast.Name):
        return None, f.id
    return None, ""


def walk_body(nodes, into_defs=False):
    """Walk statements without entering nested function/class definitions."""
    stack = list(reversed(list(nodes)))
    while stack:
        node = stack.pop()
        yield node
        if not into_defs and isinstance(node, SCOPES):
            continue
        stack.extend(reversed(list(ast.iter_child_nodes(node))))


def is_raises_with(node):
    for item in node.items:
        ctx = item.context_expr
        if isinstance(ctx, ast.Call) and callee(ctx)[1] in RAISES_CTX:
            return True
    return False


def suppress_with(node):
    for item in node.items:
        ctx = item.context_expr
        if isinstance(ctx, ast.Call) and callee(ctx)[1] == "suppress":
            return True
    return False


def is_assertion(node, helpers):
    if isinstance(node, (ast.Assert, ast.Raise)):
        return True
    if isinstance(node, WITHS) and is_raises_with(node):
        return True
    if isinstance(node, ast.Call):
        recv, name = callee(node)
        if name.startswith("assert") or HELPER_NAME.match(name):
            return True
        if name == "fail" and recv in FAIL_RECEIVERS:
            return True
        if name in RAISES_CTX or name in helpers:
            return True
    return False


def guard_raise(node):
    """raise AssertionError(...) / pytest.fail(...): a deliberate failure."""
    if isinstance(node, ast.Raise) and node.exc is not None:
        exc = node.exc.func if isinstance(node.exc, ast.Call) else node.exc
        return getattr(exc, "id", getattr(exc, "attr", "")) == "AssertionError"
    return isinstance(node, ast.Call) and callee(node) == ("pytest", "fail")


def guard_callback(stmt):
    """A nested def that fails the test if production code ever calls it."""
    return isinstance(stmt, FUNCS + (ast.ClassDef,)) and any(
        guard_raise(n) for n in walk_body(stmt.body, into_defs=True)
    )


def asserts(body, helpers):
    # Assertions in a nested callback count here; TS002 still reports a test
    # whose every assertion only runs if something calls that callback. A
    # plain raise in a callback is fault injection, not an assertion.
    if any(is_assertion(n, helpers) for n in walk_body(body)):
        return True
    nested = [n for n in walk_body(body) if isinstance(n, SCOPES)]
    return any(
        (is_assertion(n, helpers) and not isinstance(n, ast.Raise)) or guard_raise(n)
        for d in nested
        for n in walk_body([d], into_defs=True)
        if n is not d
    )


# -- modules and imported helpers ----------------------------------------------


MODULE_CACHE = {}


def module_file(base, dotted):
    key = (str(base), dotted)
    if key not in MODULE_CACHE:
        rel = Path(*dotted.split("."))
        MODULE_CACHE[key] = None
        for cand in (base / (str(rel) + ".py"), base / rel / "__init__.py"):
            if cand.is_file():
                MODULE_CACHE[key] = cand
                break
    return MODULE_CACHE[key]


def import_bases(path, root):
    """Directories an absolute import may resolve from: every ancestor of the
    test file up to the workspace root, and a src/ directory beside each."""
    bases = []
    cur = path.parent
    while True:
        bases.append(cur)
        bases.append(cur / "src")
        if cur == root or cur.parent == cur:
            break
        cur = cur.parent
    return bases


def resolve_module(path, root, node):
    if node.level:
        base = path.parent
        for _ in range(node.level - 1):
            base = base.parent
        return module_file(base, node.module) if node.module else None
    if not node.module:
        return None
    for base in import_bases(path, root):
        found = module_file(base, node.module)
        if found is not None:
            return found
    return None


HELPER_CACHE = {}


def helpers_in_file(path):
    key = str(path)
    if key not in HELPER_CACHE:
        found = set()
        try:
            tree = ast.parse(path.read_text(encoding="utf-8"), filename=key)
        except (OSError, SyntaxError, UnicodeDecodeError, ValueError):
            tree = None
        if tree is not None:
            defs = [n for n in ast.walk(tree) if isinstance(n, FUNCS)]
            changed = True
            while changed:
                changed = False
                for d in defs:
                    if d.name not in found and asserts(d.body, found):
                        found.add(d.name)
                        changed = True
        HELPER_CACHE[key] = frozenset(found)
    return HELPER_CACHE[key]


class Module:
    """One parsed test module plus the asserting helpers it can reach."""

    def __init__(self, path, root, source):
        self.path = path
        self.root = root
        self.lines = source.splitlines()
        self.tree = ast.parse(source, filename=str(path))
        self._helpers = None

    def ignored(self, line, code):
        if 1 <= line <= len(self.lines):
            m = IGNORE.search(self.lines[line - 1])
            if m and code in {c.strip() for c in m.group(1).split(",")}:
                return True
        return False

    @property
    def helpers(self):
        """Names of functions/methods (local or imported) that assert."""
        if self._helpers is None:
            found = set()
            for node in self.tree.body:
                if not isinstance(node, ast.ImportFrom):
                    continue
                target = resolve_module(self.path, self.root, node)
                if target is None:
                    continue
                imported = helpers_in_file(target)
                for alias in node.names:
                    if alias.name in imported:
                        found.add(alias.asname or alias.name)
            defs = [n for n in ast.walk(self.tree) if isinstance(n, FUNCS)]
            changed = True
            while changed:
                changed = False
                for d in defs:
                    if d.name in found or d.name.startswith("test"):
                        continue
                    if asserts(d.body, found):
                        found.add(d.name)
                        changed = True
            self._helpers = found
        return self._helpers


# -- test discovery --------------------------------------------------------------


def is_fixture(fn):
    for dec in fn.decorator_list:
        target = dec.func if isinstance(dec, ast.Call) else dec
        if isinstance(target, ast.Attribute) and target.attr == "fixture":
            return True
        if isinstance(target, ast.Name) and target.id == "fixture":
            return True
    return False


def is_test_class(node):
    if node.name.startswith("Test"):
        return True
    for base in node.bases:
        name = base.attr if isinstance(base, ast.Attribute) else getattr(base, "id", "")
        if name.endswith("TestCase"):
            return True
    return False


def tests(tree):
    """Yield (test function, enclosing class or None)."""
    for node in tree.body:
        if isinstance(node, FUNCS):
            if node.name.startswith("test") and not is_fixture(node):
                yield node, None
        elif isinstance(node, ast.ClassDef) and is_test_class(node):
            for item in node.body:
                if isinstance(item, FUNCS) and item.name.startswith("test") and not is_fixture(item):
                    yield item, node


# -- TS001 / TS002 ---------------------------------------------------------------


def is_smoke(fn, lines):
    if SMOKE_NAME.search(fn.name):
        return True
    if SMOKE_DOC.search(ast.get_docstring(fn) or ""):
        return True
    end = getattr(fn, "end_lineno", None) or fn.lineno
    comments = (line.split("#", 1)[1] for line in lines[fn.lineno - 1:end] if "#" in line)
    return any(SMOKE_DOC.search(c) for c in comments)


def single_bindings(stmts):
    """Names assigned exactly once, directly in stmts (no control flow)."""
    seen = {}
    for stmt in stmts:
        targets, value = [], None
        if isinstance(stmt, ast.Assign):
            targets, value = stmt.targets, stmt.value
        elif isinstance(stmt, ast.AnnAssign) and stmt.value is not None:
            targets, value = [stmt.target], stmt.value
        for t in targets:
            if isinstance(t, ast.Name):
                seen[t.id] = None if t.id in seen else value
    return {k: v for k, v in seen.items() if v is not None}


def nonempty_literal_iter(node, env, depth=0):
    """The iterable is visibly non-empty (a literal, or a name bound to one)."""
    if depth > 6:
        return False
    if isinstance(node, (ast.List, ast.Tuple, ast.Set)) and node.elts:
        return any(not isinstance(e, ast.Starred) for e in node.elts) or any(
            nonempty_literal_iter(e.value, env, depth + 1)
            for e in node.elts
            if isinstance(e, ast.Starred)
        )
    if isinstance(node, ast.Dict) and node.keys:
        return any(k is not None for k in node.keys)
    if isinstance(node, ast.Constant) and isinstance(node.value, (str, bytes)):
        return bool(node.value)
    if isinstance(node, ast.Name) and node.id in env:
        return nonempty_literal_iter(env[node.id], env, depth + 1)
    if not isinstance(node, ast.Call):
        if isinstance(node, (ast.ListComp, ast.SetComp, ast.GeneratorExp)) and len(node.generators) == 1:
            gen = node.generators[0]
            return not gen.ifs and nonempty_literal_iter(gen.iter, env, depth + 1)
        return False
    recv, name = callee(node)
    if isinstance(node.func, ast.Attribute) and name in {"items", "keys", "values"} and not node.args:
        return nonempty_literal_iter(node.func.value, env, depth + 1)
    if (recv, name) == (None, "range"):
        args = node.args
        if len(args) == 1 and isinstance(args[0], ast.Constant):
            return isinstance(args[0].value, int) and args[0].value > 0
        if (
            len(args) >= 2
            and all(isinstance(a, ast.Constant) for a in args[:2])
            and isinstance(args[0].value, int)
            and isinstance(args[1].value, int)
        ):
            return args[1].value > args[0].value
        return False
    if name == "pairwise" and len(node.args) == 1:
        seq = node.args[0]
        if isinstance(seq, ast.Name):
            seq = env.get(seq.id)
        return isinstance(seq, (ast.List, ast.Tuple)) and len(seq.elts) >= 2
    if recv is None and name in WRAPPERS:
        return bool(node.args) and all(nonempty_literal_iter(a, env, depth + 1) for a in node.args)
    return False


def unconditional_assert(stmts, helpers, env):
    """True if running stmts always reaches an assertion."""
    for stmt in stmts:
        if guard_callback(stmt):
            return True  # fails whenever production code calls it
        if isinstance(stmt, FUNCS + (ast.ClassDef,)):
            continue
        if isinstance(stmt, ast.If):
            body_ok = unconditional_assert(stmt.body, helpers, env)
            else_ok = unconditional_assert(stmt.orelse, helpers, env)
            if body_ok and else_ok:
                return True
            # if accepted: call() else: with pytest.raises(...): call() -- a
            # parametrized accept/reject pair; the accept arm is a smoke check.
            other = stmt.orelse if body_ok else stmt.body if else_ok else None
            if other and any(isinstance(n, ast.Call) for n in walk_body(other)):
                return True
            if isinstance(stmt.test, ast.Constant) and stmt.test.value and body_ok:
                return True
            continue
        if isinstance(stmt, FORS):
            if nonempty_literal_iter(stmt.iter, env) and asserts(stmt.body, helpers):
                return True  # every element runs the body; some branch asserts
            if unconditional_assert(stmt.orelse, helpers, env):
                return True
            continue
        if isinstance(stmt, ast.While):
            if (
                isinstance(stmt.test, ast.Constant)
                and stmt.test.value
                and unconditional_assert(stmt.body, helpers, env)
            ):
                return True
            continue
        if isinstance(stmt, TRIES):
            if (
                unconditional_assert(stmt.body, helpers, env)
                or unconditional_assert(stmt.orelse, helpers, env)
                or unconditional_assert(stmt.finalbody, helpers, env)
            ):
                return True
            continue
        if isinstance(stmt, WITHS):
            if is_raises_with(stmt) or unconditional_assert(stmt.body, helpers, env):
                return True
            continue
        if MATCH is not None and isinstance(stmt, MATCH):
            if all(unconditional_assert(c.body, helpers, env) for c in stmt.cases) and any(
                isinstance(c.pattern, ast.MatchAs) and c.pattern.pattern is None for c in stmt.cases
            ):
                return True
            continue
        if any(is_assertion(n, helpers) for n in walk_body([stmt])):
            return True
    return False


# -- TS003 -------------------------------------------------------------------------


def handler_ok(handler, helpers):
    for n in walk_body(handler.body):
        if isinstance(n, ast.Raise) or is_assertion(n, helpers):
            return True
        if isinstance(n, ast.Call):
            recv, name = callee(n)
            if name in SKIP_CALLS and recv in FAIL_RECEIVERS:
                return True
    return False


def try_body_fails(stmts):
    """The block ends in an explicit failure (pytest.fail/raise/assert False)."""
    if not stmts:
        return False
    last = stmts[-1]
    if isinstance(last, ast.Raise):
        return True
    if isinstance(last, ast.Assert) and isinstance(last.test, ast.Constant) and not last.test.value:
        return True
    if isinstance(last, ast.Expr) and isinstance(last.value, ast.Call):
        return callee(last.value)[1] == "fail"
    return False


def exc_names(node):
    elts = node.elts if isinstance(node, ast.Tuple) else [node] if node is not None else []
    out = set()
    for e in elts:
        if isinstance(e, ast.Name):
            out.add(e.id)
        elif isinstance(e, ast.Attribute):
            out.add(e.attr)
    return out


def recorded(stmts):
    """Names a block stores to or mutates through a method call."""
    out = set()
    for n in walk_body(stmts):
        if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store):
            out.add(n.id)
        elif (
            isinstance(n, ast.Call)
            and isinstance(n.func, ast.Attribute)
            and isinstance(n.func.value, ast.Name)
        ):
            out.add(n.func.value.id)
    return out


def swallows(fn, helpers):
    hits = []
    asserted_names = {
        n.id
        for a in walk_body(fn.body, into_defs=True)
        if isinstance(a, ast.Assert)
        for n in ast.walk(a)
        if isinstance(n, ast.Name)
    }
    follows_fail = set()
    for node in [fn] + list(walk_body(fn.body)):
        for field in ("body", "orelse", "finalbody"):
            block = getattr(node, field, None)
            if isinstance(block, list):
                for prev, nxt in zip(block, block[1:]):
                    if try_body_fails([nxt]):
                        follows_fail.add(id(prev))
    for node in walk_body(fn.body):
        if isinstance(node, TRIES):
            expects_raise = (
                try_body_fails(node.body)
                or try_body_fails(node.orelse)
                or id(node) in follows_fail
            )
            for h in node.handlers:
                names = exc_names(h.type)
                if names and names <= CLEANUP_EXC:
                    continue  # task cancellation/teardown, not the behavior under test
                if expects_raise:
                    continue  # try: call(); raise AssertionError / except Expected: pass
                inside = {id(a) for a in walk_body(h.body) if isinstance(a, ast.Assert)}
                asserted_after = {
                    n.id
                    for a in walk_body(fn.body, into_defs=True)
                    if isinstance(a, ast.Assert) and id(a) not in inside
                    for n in ast.walk(a)
                    if isinstance(n, ast.Name)
                }
                if recorded(h.body) & asserted_after:
                    continue  # except E as exc: caught = exc ... assert caught
                if any(isinstance(n, ast.Raise) for n in walk_body(node.body)):
                    continue  # the test raises on purpose inside the try
                if handler_ok(h, helpers):
                    if any(isinstance(n, ast.Raise) for n in walk_body(h.body)):
                        continue  # re-raises
                    if recorded(node.body) & asserted_names:
                        continue  # try: x(); ok.append(..) / except: assert ..; assert ok
                    hits.append((h.lineno, "asserts only inside except; use pytest.raises"))
                    continue
                hits.append((h.lineno, "except handler neither raises nor asserts"))
        elif isinstance(node, WITHS) and suppress_with(node):
            names = set()
            for item in node.items:
                ctx = item.context_expr
                if isinstance(ctx, ast.Call) and callee(ctx)[1] == "suppress":
                    for a in ctx.args:
                        names |= exc_names(a)
            if names and names <= CLEANUP_EXC:
                continue
            hits.append((node.lineno, "contextlib.suppress hides the outcome"))
    return hits


# -- TS004 -------------------------------------------------------------------------


STRICT_CACHE = {}


def xfail_strict(path, root):
    """True when the project's pytest configuration makes every xfail strict."""
    cur = path.parent
    while True:
        key = str(cur)
        if key not in STRICT_CACHE:
            strict = False
            for name in ("pyproject.toml", "pytest.ini", "tox.ini", "setup.cfg"):
                try:
                    if XFAIL_STRICT.search((cur / name).read_text(encoding="utf-8")):
                        strict = True
                        break
                except (OSError, UnicodeDecodeError):
                    continue
            STRICT_CACHE[key] = strict
        if STRICT_CACHE[key]:
            return True
        if cur == root or cur.parent == cur:
            return False
        cur = cur.parent


def truthy_const(node):
    return isinstance(node, ast.Constant) and bool(node.value)


def mark_hit(mark, strict_default):
    """Why a decorator or pytestmark entry turns the test off, or None."""
    call = mark if isinstance(mark, ast.Call) else None
    target = call.func if call else mark
    name = target.attr if isinstance(target, ast.Attribute) else getattr(target, "id", "")
    if name == "skip":
        return "unconditional skip"
    if name in {"skipif", "skipIf"} and call and call.args and truthy_const(call.args[0]):
        return "skipif on a constant"
    if (
        name == "skipUnless"
        and call
        and call.args
        and isinstance(call.args[0], ast.Constant)
        and not call.args[0].value
    ):
        return "skipUnless on a constant"
    if name == "xfail" and not strict_default:
        strict = None
        if call:
            for kw in call.keywords:
                if kw.arg == "strict":
                    strict = kw.value
            if call.args and isinstance(call.args[0], ast.Constant) and not call.args[0].value:
                return None
        if not (isinstance(strict, ast.Constant) and strict.value is True):
            return "xfail without strict=True passes either way"
    return None


def always_off(fn, cls, strict_default):
    hits = []
    for dec in list(fn.decorator_list) + (list(cls.decorator_list) if cls else []):
        reason = mark_hit(dec, strict_default)
        if reason:
            hits.append((dec.lineno, reason))
    body = [s for s in fn.body if not (isinstance(s, ast.Expr) and isinstance(s.value, ast.Constant))]
    if body and isinstance(body[0], ast.Expr) and isinstance(body[0].value, ast.Call):
        recv, name = callee(body[0].value)
        if recv in FAIL_RECEIVERS and name in {"skip", "skipTest"}:
            hits.append((body[0].lineno, "skips before any work"))
    return hits


def module_always_off(tree, strict_default):
    hits = []
    for node in tree.body:
        if isinstance(node, ast.Assign) and any(
            isinstance(t, ast.Name) and t.id == "pytestmark" for t in node.targets
        ):
            marks = node.value.elts if isinstance(node.value, (ast.List, ast.Tuple)) else [node.value]
            for mark in marks:
                reason = mark_hit(mark, strict_default)
                if reason:
                    hits.append((node.lineno, "module-level " + reason))
        if isinstance(node, ast.Expr) and isinstance(node.value, ast.Call):
            recv, name = callee(node.value)
            kws = {k.arg for k in node.value.keywords}
            if recv == "pytest" and name == "skip" and "allow_module_level" in kws:
                hits.append((node.lineno, "module-level pytest.skip"))
    return hits


# -- TS005 -------------------------------------------------------------------------


def is_mock_factory(call):
    recv, name = callee(call)
    return name in MOCK_FACTORIES or (recv, name) in PATCHERS


def arg_names(fn):
    args = fn.args
    return {a.arg for a in args.args + args.kwonlyargs + getattr(args, "posonlyargs", [])}


class Taint:
    """Which names in one test are bound only to literals or mock config."""

    def __init__(self, fn):
        self.assigns = defaultdict(list)
        self.mocks = set()
        self.params = arg_names(fn)
        self.escaped = set()
        # A literal bound under if/for/while/try/with only holds when
        # production code steers control flow there, so it is not inert.
        conditional = set()
        for stmt in fn.body:
            if not isinstance(stmt, (ast.Assign, ast.AnnAssign, ast.Expr, ast.AugAssign)):
                conditional |= {id(n) for n in ast.walk(stmt)}
        for node in walk_body(fn.body):
            if isinstance(node, ast.Assign):
                for t in node.targets:
                    if id(node) in conditional and not (
                        isinstance(node.value, ast.Call) and is_mock_factory(node.value)
                    ):
                        self.bind(t, None)
                    else:
                        self.bind(t, node.value)
            elif isinstance(node, ast.AnnAssign) and node.value is not None:
                self.bind(node.target, None if id(node) in conditional else node.value)
            elif isinstance(node, (ast.AugAssign,) + FORS):
                self.bind(node.target, None)
            elif isinstance(node, ast.NamedExpr):
                self.bind(node.target, node.value)
            elif isinstance(node, WITHS):
                for item in node.items:
                    if item.optional_vars is None:
                        continue
                    ctx = item.context_expr
                    is_patch = isinstance(ctx, ast.Call) and is_mock_factory(ctx)
                    if is_patch and isinstance(item.optional_vars, ast.Name):
                        self.mocks.add(item.optional_vars.id)
                        self.assigns[item.optional_vars.id].append(ctx)
                    else:
                        self.bind(item.optional_vars, None)
        for node in walk_body(fn.body, into_defs=True):
            if isinstance(node, (ast.Global, ast.Nonlocal)):
                for n in node.names:
                    self.assigns[n].append(None)
        # A name read outside an assert (passed to a call, mutated through a
        # method, captured by a closure) may be changed by production code.
        in_assert = set()
        for node in walk_body(fn.body):
            if isinstance(node, ast.Assert):
                in_assert |= {id(n) for n in ast.walk(node)}
        for node in walk_body(fn.body, into_defs=True):
            if isinstance(node, ast.Name) and isinstance(node.ctx, ast.Load) and id(node) not in in_assert:
                if node.id not in self.mocks:
                    self.escaped.add(node.id)
            elif isinstance(node, ast.Call) and not (
                isinstance(node.func, ast.Name) and node.func.id in PURE_BUILTINS
            ):
                parts = list(node.args) + [k.value for k in node.keywords]
                if isinstance(node.func, ast.Attribute):
                    parts.append(node.func.value)
                for part in parts:
                    for n in ast.walk(part):
                        if isinstance(n, ast.Name) and n.id not in self.mocks:
                            self.escaped.add(n.id)

    def bind(self, target, value):
        if isinstance(target, ast.Name):
            self.assigns[target.id].append(value)
            if isinstance(value, ast.Call) and is_mock_factory(value):
                self.mocks.add(target.id)
        elif isinstance(target, (ast.Tuple, ast.List)):
            for elt in target.elts:
                self.bind(elt.value if isinstance(elt, ast.Starred) else elt, None)

    def mock_root(self, node):
        attrs = []
        while True:
            if isinstance(node, ast.Attribute):
                attrs.append(node.attr)
                node = node.value
            elif isinstance(node, ast.Call):
                attrs.append("()")
                node = node.func
            elif isinstance(node, ast.Await):
                node = node.value
            else:
                break
        if isinstance(node, ast.Name) and node.id in self.mocks:
            return node.id, list(reversed(attrs))
        return None, []

    def inert(self, node, depth=0):
        """No production call or unknown input can change this value."""
        if depth > 8:
            return False
        if isinstance(node, ast.Constant):
            return True
        if isinstance(node, (ast.List, ast.Tuple, ast.Set)):
            return all(self.inert(e, depth + 1) for e in node.elts)
        if isinstance(node, ast.Dict):
            return all(k is None or self.inert(k, depth + 1) for k in node.keys) and all(
                self.inert(v, depth + 1) for v in node.values
            )
        if isinstance(node, ast.UnaryOp):
            return self.inert(node.operand, depth + 1)
        if isinstance(node, ast.BinOp):
            return self.inert(node.left, depth + 1) and self.inert(node.right, depth + 1)
        if isinstance(node, ast.JoinedStr):
            return all(self.inert(v, depth + 1) for v in node.values)
        if isinstance(node, ast.FormattedValue):
            return self.inert(node.value, depth + 1)
        if isinstance(node, ast.Name):
            if node.id in self.mocks:
                return False  # the mock object itself, compared by identity
            values = self.assigns.get(node.id)
            if not values or node.id in self.params or node.id in self.escaped:
                return False
            return all(v is not None and self.inert(v, depth + 1) for v in values)
        root, attrs = self.mock_root(node)
        if root is not None:
            if any(a in MOCK_STATE or a.startswith("assert") for a in attrs):
                return False
            # configured value: m.return_value, m.x.side_effect, m(), m.method()
            return (
                bool(attrs)
                and (attrs[-1] in MOCK_CONFIG or attrs[-1] == "()")
                and all(a == "()" or a in MOCK_CONFIG or not a.startswith("_") for a in attrs)
                and all(
                    self.inert(arg, depth + 1)
                    for c in ast.walk(node)
                    if isinstance(c, ast.Call)
                    for arg in c.args
                )
            )
        if isinstance(node, ast.Call):
            recv, name = callee(node)
            if recv is None and name in PURE_BUILTINS:
                return all(self.inert(a, depth + 1) for a in node.args) and all(
                    self.inert(k.value, depth + 1) for k in node.keywords
                )
            return False
        if isinstance(node, ast.Subscript):
            return self.inert(node.value, depth + 1) and self.inert(node.slice, depth + 1)
        return False


def assert_operands(test):
    if isinstance(test, ast.Compare):
        return [test.left] + list(test.comparators)
    if isinstance(test, ast.BoolOp):
        out = []
        for v in test.values:
            ops = assert_operands(v)
            if ops is None:
                return None
            out += ops
        return out
    if isinstance(test, ast.UnaryOp) and isinstance(test.op, ast.Not):
        return assert_operands(test.operand)
    if isinstance(test, ast.Call):
        recv, name = callee(test)
        if recv is None and name in {"isinstance", "all", "any", "len", "bool", "callable", "hasattr"}:
            return list(test.args)
        return None
    return [test]


def import_names(nodes):
    names = set()
    for node in nodes:
        if isinstance(node, (ast.Import, ast.ImportFrom)):
            for alias in node.names:
                names.add(alias.asname or alias.name.split(".")[0])
    return names


def imported_submodules(mod):
    """Names bound by from pkg import name where pkg.name is a module."""
    out = set()
    for node in ast.walk(mod.tree):
        if isinstance(node, ast.ImportFrom) and node.module and not node.level:
            for alias in node.names:
                dotted = node.module + "." + alias.name
                if any(module_file(base, dotted) for base in import_bases(mod.path, mod.root)):
                    out.add(alias.asname or alias.name)
    return out


OPERAND_NODES = (
    ast.Name, ast.Attribute, ast.Call, ast.Await, ast.Subscript,
    ast.List, ast.Tuple, ast.Dict, ast.Set,
)


def tautologies(fn, module_imports, module_nodes, submodules):
    taint = None
    hits = []
    local_assigned = {
        n.id for n in walk_body(fn.body) if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store)
    }
    modules = {
        a.asname or a.name.split(".")[0]
        for n in list(fn.body) + list(module_nodes)
        if isinstance(n, ast.Import)
        for a in n.names
    } | submodules
    imported = (module_imports - local_assigned - arg_names(fn)) | import_names(walk_body(fn.body))
    for node in walk_body(fn.body):
        if not isinstance(node, ast.Assert):
            continue
        if isinstance(node.test, ast.Tuple):
            if node.test.elts:
                hits.append((node.lineno, "assert on a tuple is always true"))
            continue
        if (
            isinstance(node.test, ast.Compare)
            and len(node.test.comparators) == 1
            and ast.dump(node.test.left) == ast.dump(node.test.comparators[0])
            and not any(isinstance(n, (ast.Call, ast.Await)) for n in ast.walk(node.test.left))
        ):
            hits.append((node.lineno, "compares a value with itself"))
            continue
        t = node.test
        if (
            isinstance(t, ast.Compare)
            and len(t.ops) == 1
            and isinstance(t.ops[0], ast.IsNot)
            and isinstance(t.comparators[0], ast.Constant)
            and t.comparators[0].value is None
        ):
            t = t.left
        # X is not None on an import always holds; bare truthiness only always
        # holds for a module or a class (a constant may be empty).
        if isinstance(t, ast.Name) and t.id in imported and (t.id in modules or CAPWORDS.match(t.id)):
            hits.append((node.lineno, "imported name %r is never None/falsy" % t.id))
            continue
        if isinstance(node.test, ast.Constant):
            if node.test.value:
                hits.append((node.lineno, "assert on a truthy constant"))
            continue  # assert False is an explicit failure
        ops = assert_operands(node.test)
        if not ops or (
            not any(isinstance(o, ast.Constant) for o in ops)
            and not all(isinstance(o, OPERAND_NODES) for o in ops)
        ):
            continue
        taint = taint or Taint(fn)
        if all(taint.inert(o) for o in ops):
            hits.append((node.lineno, "operands are literals or mock-configured values"))
    return hits


# -- driver ------------------------------------------------------------------------


def first_code_line(fn):
    """Line of the first statement after the docstring (or the docstring)."""
    body = fn.body
    has_doc = (
        isinstance(body[0], ast.Expr)
        and isinstance(body[0].value, ast.Constant)
        and isinstance(body[0].value.value, str)
    )
    return body[1].lineno if has_doc and len(body) > 1 else body[0].lineno


def check_module(mod, rel):
    out = []
    seen = set()
    helpers = mod.helpers

    def add(line, code, test, detail="", fn=None):
        # The pragma may sit on the reported line, or anywhere from the def
        # line to the test's first statement (a comment opening the body).
        header = range(fn.lineno, first_code_line(fn) + 1) if fn is not None else ()
        if mod.ignored(line, code) or any(mod.ignored(h, code) for h in header):
            return
        if (line, code) in seen:
            return  # one class-level decorator reaches every test in the class
        seen.add((line, code))
        out.append({
            "path": rel, "line": line, "code": code,
            "message": MESSAGES[code], "test": test, "detail": detail,
        })

    strict_default = xfail_strict(mod.path, mod.root)
    module_imports = import_names(mod.tree.body)
    module_env = single_bindings(mod.tree.body)
    submodules = imported_submodules(mod)
    for line, detail in module_always_off(mod.tree, strict_default):
        add(line, "TS004", "<module>", detail)
    for fn, cls in tests(mod.tree):
        name = cls.name + "." + fn.name if cls else fn.name
        for line, detail in always_off(fn, cls, strict_default):
            add(line, "TS004", name, detail, fn)
        if not asserts(fn.body, helpers):
            if not is_smoke(fn, mod.lines):
                add(fn.lineno, "TS001", name, "", fn)
        else:
            env = dict(module_env)
            env.update(single_bindings(fn.body))
            if not unconditional_assert(fn.body, helpers, env):
                add(fn.lineno, "TS002", name, "", fn)
        for line, detail in swallows(fn, helpers):
            add(line, "TS003", name, detail, fn)
        for line, detail in tautologies(fn, module_imports, mod.tree.body, submodules):
            add(line, "TS005", name, detail, fn)
    return out


def main(argv):
    root = Path(argv[0]).resolve()
    result = {"checked": [], "findings": [], "unchecked": []}
    for rel in argv[1:]:
        path = root / rel
        try:
            mod = Module(path, root, path.read_text(encoding="utf-8"))
        except (SyntaxError, ValueError) as exc:
            result["unchecked"].append({"path": rel, "reason": "cannot parse: %s" % exc})
            continue
        except (OSError, UnicodeDecodeError) as exc:
            result["unchecked"].append({"path": rel, "reason": "cannot read: %s" % exc})
            continue
        result["checked"].append(rel)
        result["findings"] += check_module(mod, rel)
    json.dump(result, sys.stdout)


main(sys.argv[1:])
`;
