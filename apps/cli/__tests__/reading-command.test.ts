import { describe, expect, it } from "vitest";
import { onlyReads } from "../../../.agents/hooks/core/reading-command.ts";

describe("onlyReads", () => {
  it.each([
    "ls",
    "cd web && ls -la src | head -20",
    "cat a.ts b.ts; echo ---; wc -l a.ts",
    "cat a.ts 2>/dev/null || true",
    "grep -rn 'a > b' src 2>&1 | cut -c1-200",
    "echo 'rm a.ts; $(make)'",
    "sort -rn -k2,2 a.txt | uniq -c",
    "rg --files -g '*.ts' | wc -l",
    "find . -name '*.ts' -not -path './dist/*' -type f",
    "fd -e ts . src",
    "sed -n '10,20p' a.ts",
    "sed -n '1p;/^start/,/end$/p' a.ts",
    "sed -E 's/a\\/b;c/d/g; $d' a.ts",
    "git status --short",
    "git -C web --no-pager log --oneline -5 -- a.ts",
    "git show HEAD~1:a.ts | head",
    "# a note",
    "",
  ])("is true for %j", (command) => {
    expect(onlyReads(command)).toBe(true);
  });

  it.each([
    // Programs that write, or that nobody here knows.
    "make",
    "ls && npm test",
    "cat a.ts | tee b.ts",
    "./ls",
    "PATH=. ls",
    "sudo ls",
    "for f in a b; do cat $f; done",
    "constructor a",
    // A file as the target.
    "echo a > b.ts",
    "ls >> b.ts",
    "ls 2> b.ts",
    "ls &> b.ts",
    "echo a 1<> b.ts",
    "> b.ts",
    "2> b.ts",
    // Commands inside of it.
    "ls $(make)",
    'echo "`make`"',
    "diff <(make) a.ts",
    "echo a > >(tee b.ts)",
    "(ls)",
    "cat <<END\n$(make)\nEND",
    // What not every shell reads in the same way.
    "echo $'it\\'s'; make",
    "ls *(e:'make':)",
    "cat =(make)",
    "ls \\\r\nmake",
    `echo "$\{x//'"'/}"; make`,
    `echo $\{x:- #a}; make`,
    "echo 'a; make",
    // Options that write or start a program.
    "find . -name '*.ts' -exec sed -i s/a/b/ {} +",
    "find . -name '*.ts' -delete",
    "find . -fprint b.ts",
    "fd -e ts -x rm",
    "fd -Hx rm",
    "fd --exec-batch rm",
    "rg --pre ./run a",
    "sort -o b.ts a.ts",
    "sort -uob.ts a.ts",
    "sort a.ts --output=b.ts",
    "uniq a.ts b.ts",
    "git diff --output=b.ts",
    "git grep -nOvi a",
    "git grep --open-files-in-pager=vi a",
    "git checkout a.ts",
    "git stash",
    "git -c alias.x='!make' x",
    "git -C web checkout a.ts",
    "git",
    // What only the shell can fill in.
    "$x a.ts",
    "find . $x",
    "git diff $x",
    "sed -n 1p $x",
    // `sed` can write by its options and by its script.
    "sed -i s/a/b/ a.ts",
    "sed s/a/b/ a.ts -i",
    "sed -i.bak -n 1p a.ts",
    "sed --in-place s/a/b/ a.ts",
    "sed -n 'w b.ts' a.ts",
    "sed -n '1p;w b.ts' a.ts",
    "sed -n '/a/w b.ts' a.ts",
    "sed 's/a/b/w b.ts' a.ts",
    "sed 's/a/make/e' a.ts",
    "sed '1e make' a.ts",
    "sed -f a.sed a.ts",
    "sed",
  ])("is false for %j", (command) => {
    expect(onlyReads(command)).toBe(false);
  });
});
