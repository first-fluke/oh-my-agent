// Reads a command line as a shell does, as far as its text tells: which programs
// it calls, with which words, and which of them a pipe joins. It runs nothing
// and fills in nothing.

/** One call of a program, or a group `( … )`. */
export interface ShellCall {
  /** Without quotes. What only a shell can fill in stays as written: `$x`. */
  words: string[];
  /** The command lines of a group. */
  group?: ShellCall[][];
  /** It reads a file or a block: `< list.txt`, `<<EOF`. */
  reads: boolean;
  /** Its output goes to a file. */
  writes: boolean;
  /** The text of its block. */
  block?: string;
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
      if (call.words.length > 0 || call.group || call.writes)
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
        call = newCall(); // It was a pattern of `case`.
        endPipeline();
      } else {
        call.words.push(this.word());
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
    const target = this.word();
    if (sign === "<<" || sign === "<<-")
      this.blocks.push({ call, end: target });
    if (sign.startsWith("<")) call.reads = true;
    else if (from !== "2" && !NO_FILE.test(target)) call.writes = true;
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

  /** One word without its quotes. */
  private word(): string {
    let word = "";
    for (;;) {
      const [char = "", next = ""] = this.text.slice(this.at, this.at + 2);
      if (char === "\\") {
        if (next !== "\n") word += next;
        this.at += 2;
      } else if (char === "'") {
        const end = this.text.indexOf("'", this.at + 1);
        const stop = end < 0 ? this.text.length : end;
        word += this.text.slice(this.at + 1, stop);
        this.at = stop + 1;
      } else if (char === '"') {
        word += this.quoted();
      } else if (
        char === "`" ||
        (next === "(" && /[$<>]/.test(char)) ||
        (char === "(" && word !== "")
      ) {
        word += this.inner();
      } else if (char === "" || /[ \t\r\n;|&<>()]/.test(char)) {
        return word;
      } else {
        word += char;
        this.at++;
      }
    }
  }

  /** The text between two `"`. */
  private quoted(): string {
    let text = "";
    this.at++;
    while (this.at < this.text.length) {
      const [char = "", next = ""] = this.text.slice(this.at, this.at + 2);
      if (char === '"') {
        this.at++;
        break;
      }
      if (char === "`" || (char === "$" && next === "(")) {
        text += this.inner();
      } else if (char === "\\") {
        text += /["\\$`]/.test(next) ? next : next === "\n" ? "" : char + next;
        this.at += 2;
      } else {
        text += char;
        this.at++;
      }
    }
    return text;
  }

  /** A command inside of a word, as it is written: `$(…)`, `<(…)`. */
  private inner(): string {
    const from = this.at;
    if (this.text[from] === "`") {
      const end = this.text.indexOf("`", from + 1);
      this.at = end < 0 ? this.text.length : end + 1;
    } else {
      this.at = this.text.indexOf("(", from) + 1;
      this.pipelines(true);
    }
    return this.text.slice(from, this.at);
  }
}
