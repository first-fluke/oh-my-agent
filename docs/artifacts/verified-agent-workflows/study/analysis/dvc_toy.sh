#!/bin/bash
# How DVC answers in a project of four small files, for results-two-methods.md. It needs Git and DVC, and runs no test.
#   bash analysis/dvc_toy.sh <the program dvc> <a new folder outside of any Git checkout>
# Stage P stands for a task: `check.sh` is its check, `in.txt` its declared input, `out.txt` the file that it delivers.
# Stage Q depends on P through this file. `persist` keeps a delivered file when its stage runs, because the agent wrote it.
set -eu
dvc() { DVC_NO_ANALYTICS=1 "$DVC" "$@"; }
say() { echo; echo "== $*"; }
status() { echo "dvc status: $(dvc status --json --with-deps Q)"; }
pipeline() { # $1: a line of P's command, $2: what a check prints when it runs
  cat > dvc.yaml <<Y
stages:
  P:
    cmd: $1
    deps: [in.txt]
    outs:
      - out.txt: {persist: true}
  Q:
    cmd: echo "    the check of Q runs"
    deps: [doc.txt, out.txt]
Y
}
fresh() { # the state after both agents have claimed, with their checks run through DVC
  rm -rf .dvc dvc.lock; dvc init -q --no-scm -f; echo right > in.txt; echo delivered > out.txt; echo doc > doc.txt; echo new > other.txt
  pipeline "sh check.sh"; dvc commit -q -f P Q
}
DVC=$1; mkdir "$2"; cd "$2"
printf 'echo "    the check of P runs"\ngrep -q right in.txt\n' > check.sh
echo "DVC $(dvc --version)"
say "Both stages were recorded, and nothing has changed since"; fresh; status
say "A stage that nobody has run"; rm dvc.lock; status
say "A stage whose last run failed"; echo wrong > in.txt; dvc repro P > /dev/null 2>&1 || echo "dvc repro: exit status $?"; status
say "The command has changed (S8)"; fresh; pipeline "sh check.sh && true"; status
say "An input has changed (S3 to S6)"; fresh; echo "right, too" > in.txt; status
say "A file that no stage names has changed (S12)"; fresh; echo newer > other.txt; status
say "The delivered file has changed (S10 and S11)"; fresh; echo broken > out.txt; status
say "The same, then dvc repro: the check runs again and passes, and DVC records the changed file"
dvc repro P 2> /dev/null | grep "runs"; status; echo "out.txt: $(cat out.txt)"
say "The same, then dvc checkout: the delivered file is back"; fresh; echo broken > out.txt; dvc checkout -q -f; status; echo "out.txt: $(cat out.txt)"
