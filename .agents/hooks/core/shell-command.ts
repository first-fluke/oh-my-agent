// Reads a command line as a shell does, as far as its text tells: which programs
// it calls, with which words, and which of them a pipe joins. It runs nothing
// and fills in nothing.

/** One call of a program, or a group `( … )`. */
export interface ShellCall {
  /** Without quotes. What only a shell can fill in stays as written: `$x`. */
  words: string[];
  /** The command lines of a group. */
  group?: ShellCall[][];
  /** The command lines inside of its words: `$(…)`, `<(…)`. */
  inner?: ShellCall[][];
  /** It reads a file or a block: `< list.txt`, `<<EOF`. */
  reads: boolean;
  /** Its output goes to a file. */
  writes: boolean;
  /** So do its errors: `2> log.txt`. */
  writesErrors?: boolean;
  /** The text of its block. */
  block?: string;
  /** Shells differ on its words: `$'it\'s'`, `*(e:'b':)`, a quote without end. */
  unclear?: boolean;
}

/** `>`, `2>&`, `<<` and so on. `<(…)` is part of a word. */
const REDIRECTION = /(\d*|&)(<<<|<<-?|<>|<&|<(?!\()|>&|>>|>\||>(?!\())/y;
/** What ends a call. After a single `|` the next one reads its output. */
const OPERATOR = /\|\||\|&?|&&|&|;;&|;[;&]?|\n/y;
/** Nothing between two words. A `#` inside of a word starts no comment. */
const BLANK = /(?:[ \t\r]|\\\r?\n)+|#[^\n]*/y;
/** Output that goes here is in no file. */
const NO_FILE = /^(?:\/dev\/(?:null|stdout|stderr|tty)|\d+|-)$/;

const newCall = (): ShellCall => ({ words: [], reads: false, writes: false });

/** The pipelines of a command line in their order, each one with its calls. */
export function readCommandLine(text: string): ShellCall[][] {
  return new Reader(text).pipelines(false);
}

class Reader {
  private at = 0;
  /** Blocks whose text starts on the next line. */
  private readonly blocks: { call: ShellCall; end: string }[] = [];

  constructor(private readonly text: string) {}

  /** All pipelines up to the end, or up to the `)` of a group. */
  pipelines(inGroup: boolean): ShellCall[][] {
    const found: ShellCall[][] = [];
    let pipeline: ShellCall[] = [];
    let call = newCall();
    const endCall = () => {
      const { words, group, writes, writesErrors } = call;
      if (words.length > 0 || group || writes || writesErrors)
        pipeline.push(call);
      call = newCall();
    };
    const endPipeline = () => {
      endCall();
      if (pipeline.length > 0) found.push(pipeline);
      pipeline = [];
    };
    while (this.at < this.text.length) {
      if (this.take(BLANK)) continue;
      const redirection = this.take(REDIRECTION);
      if (redirection) {
        this.redirect(call, redirection[1] ?? "", redirection[2] ?? "");
        continue;
      }
      const operator = this.take(OPERATOR)?.[0];
      if (operator) {
        if (operator === "|" || operator === "|&") endCall();
        else endPipeline();
        if (operator === "\n") this.readBlocks();
      } else if (this.text[this.at] === "(") {
        this.at++;
        call.group = this.pipelines(true);
      } else if (this.text[this.at] === ")") {
        this.at++;
        if (inGroup) break;
        // It ends a pattern of `case x in`, which is no call.
        call.words.splice(call.words[0] === "case" ? 3 : 0);
        endPipeline();
      } else {
        call.words.push(this.word(call));
      }
    }
    endPipeline();
    return found;
  }

  private take(pattern: RegExp): RegExpExecArray | null {
    pattern.lastIndex = this.at;
    const match = pattern.exec(this.text);
    if (match) this.at = pattern.lastIndex;
    return match;
  }

  private redirect(call: ShellCall, from: string, sign: string): void {
    this.take(BLANK);
    const target = this.word(call);
    if (sign === "<<" || sign === "<<-")
      this.blocks.push({ call, end: target });
    if (sign.startsWith("<")) call.reads = true;
    if (/^<(?!>)/.test(sign) || NO_FILE.test(target)) return;
    if (from === "2") call.writesErrors = true;
    else call.writes = true;
  }

  private readBlocks(): void {
    for (const { call, end } of this.blocks.splice(0)) {
      const lines = this.text.slice(this.at).split("\n");
      const last = lines.findIndex((line) => line.trim() === end);
      const block = last < 0 ? lines : lines.slice(0, last);
      call.block = block.join("\n");
      // To the line behind its end, where the next block can start.
      this.at += [...block, ...lines.slice(last, last + 1), ""].join(
        "\n",
      ).length;
    }
  }

  /** One word of a call without its quotes. */
  private word(call: ShellCall): string {
    let word = "";
    for (;;) {
      const [char = "", next = ""] = this.text.slice(this.at, this.at + 2);
      if (char + next === "$'" || (char === "(" && word)) call.unclear = true;
      if (char === "\\") {
        if (next !== "\n") word += next;
        this.at += 2;
      } else if (char === "'") {
        const end = this.text.indexOf("'", this.at + 1);
        if (end < 0) call.unclear = true;
        const stop = end < 0 ? this.text.length : end;
        word += this.text.slice(this.at + 1, stop);
        this.at = stop + 1;
      } else if (char === '"') {
        word += this.quoted(call);
      } else if (
        char === "`" ||
        (next === "(" && /[$<>]/.test(char)) ||
        (char === "(" && word !== "")
      ) {
        word += this.inner(call);
      } else if (char === "" || /[ \t\r\n;|&<>()]/.test(char)) {
        return word;
      } else {
        word += char;
        this.at++;
      }
    }
  }

  /** The text between two `"`. */
  private quoted(call: ShellCall): string {
    let text = "";
    this.at++;
    while (this.at < this.text.length) {
      const [char = "", next = ""] = this.text.slice(this.at, this.at + 2);
      if (char === '"') {
        this.at++;
        return text;
      }
      if (char === "`" || (char === "$" && next === "(")) {
        text += this.inner(call);
      } else if (char === "\\") {
        text += /["\\$`]/.test(next) ? next : next === "\n" ? "" : char + next;
        this.at += 2;
      } else {
        text += char;
        this.at++;
      }
    }
    call.unclear = true;
    return text;
  }

  /** A part of a word in brackets or backticks, as it is written. */
  private inner(call: ShellCall): string {
    const from = this.at;
    let lines: ShellCall[][] = [];
    if (this.text[from] === "`") {
      const next = this.text.indexOf("`", from + 1);
      const end = next < 0 ? this.text.length : next;
      this.at = end + 1;
      lines = readCommandLine(this.text.slice(from + 1, end));
    } else if (this.text.startsWith("$((", from)) {
      this.sum(call);
    } else {
      this.at = this.text.indexOf("(", from) + 1;
      lines = this.pipelines(true);
      // A list `x=(a b)` calls only what stands inside of its words.
      if (this.text[from] === "(")
        lines = lines.flat().flatMap(({ inner = [] }) => inner);
    }
    if (lines.length > 0) call.inner = [...(call.inner ?? []), ...lines];
    return this.text.slice(from, this.at);
  }

  /** To the end of a sum `$((1 + 2))`, which calls only its `$(…)`. */
  private sum(call: ShellCall): void {
    this.at++;
    let open = 0;
    do {
      const [char = "", next = ""] = this.text.slice(this.at, this.at + 2);
      if (char === "`" || (char === "$" && next === "(")) {
        this.inner(call);
        continue;
      }
      if (char === "(") open++;
      if (char === ")") open--;
      this.at++;
    } while (open > 0 && this.at < this.text.length);
  }
}
