/**
 * oh-my-agent — tells a call of a workflow from a mention of its name.
 *
 * "work mode" is an ordinary word ("Add a work mode toggle"), and people talk
 * about OMA's own names too ("Delete the oma-mode state file"). A name starts
 * its workflow only in a sentence that calls it.
 *
 * In the patterns `@` is the name, together with a "mode" that belongs to it.
 */

// Words in front of a request.
const LEAD = String.raw`^(?:(?:please|hey|so|ok(?:ay)?|now|just|let'?s|can you|could you|go ahead and|we should|i(?: want|'d like) (?:you )?to)[\s,]+)*`;
// Words that begin a statement: "in @, the header is dark".
const SUBJECT = String.raw`(?:the|an?|this|that|these|those|my|our|your|his|her|its|their|it|there|i|we|you|they|he|she|is|are|was|were|does|did|when|if)\b`;
const START = "(?:use|do|run|start|launch|kick off|switch to|go (?:to|with))";
// The request goes on: "use @ for this", but not "use the @ enum".
const NEXT = String.raw`(?=\s*(?:[.!,:;]|$)|\s+(?:for|to|on|and|then|here|now|please)\b)`;
const END = String.raw`(?=(?:,? please)?[\s.!]*$)`;

/** What follows a name that opens a sentence but is only talked about. */
const MENTION = [
  // "@ is slow", "@ stopped halfway", "@ state file"
  String.raw`['’]s\b`,
  String.raw` (?!need|feed|seed|embed|speed|proceed)\w+ed\b`,
  String.raw` (?:is|are|was|were|has|had|does|did|doesn't|didn't|isn't|won't|still|never|always|keeps|fails|stops|starts|takes|got|hung|ran|wrote|made|broke|or|vs|and (?:oma|work|ul))\b`,
  String.raw` (?:state|files?|hooks?|sessions?|docs)\b`,
  // "@가 느려", "@ 말고", "@ 상태 파일", "@ 끝났어", "@ 어떻게 꺼"
  String.raw`\p{sc=Hangul}`,
  " (?:말고|없이|쓰지|끄|꺼|그만|중단|중지|종료|취소|멈|때문|상태|파일|훅|세션|문서|설명|결과)",
  String.raw`.*(?:[았었했됐났썼갔왔졌렸켰겼췄쳤겠있없](?:어|다|네|음|는데|더라)|안 ?(?:돼|됨)|중이야)(?:요|ㅠ|ㅜ|[\s.!])*$`,
  String.raw` (?:왜|언제|어떻게)(?!.*(?:줘|주세요|하자|해|봐)[\s.!]*$)`,
  // "@は遅い"
  String.raw`\p{sc=Hiragana}`,
].join("|");

// "@로 고쳐줘", but not "@로 바꾸는 버튼", "@로 만든 파일", "@로 돌렸더니"
const KO_WITH = String.raw`@ ?(?:으로|로)(?=[\s,.!]|$)(?! (?:\S*(?:하|되|바꾸|바뀌|가|리|쓰)(?:는|던|면|게|지)(?: |$)|\S*[았었했됐났썼갔왔졌렸켰겼췄쳤]|(?:작업|작성|생성|시작|실행|수정|구현|전환|설정|변경)?(?:한(?! ?번)|된|할|될) |(?:만든|고친|돌린|바꾼|바뀐|끝난|나온|남긴|멈춘|짠|쓴) ))`;
// "@ 켜줘", "@를 써서"
const KO_RUN = String.raw`@(?:을|를)? ?(?:켜|돌려|써|해|실행해|시작해|사용해) ?(?:줘|주세요|줄래|서|고)?(?=[\s,.!]|$)`;

const patterns = (...sources: string[]) =>
  sources.map((source) => new RegExp(source, "u"));

/** Calls, whichever name it is. */
const CALLS = patterns(
  // "@: fix the login bug", "in @, fix the login bug", "@", but not
  // "in @, the header is dark" or "@, sleep mode and focus mode"
  `${LEAD}(?:(?:in|with) )?@(?:\\s*:|,(?! ${SUBJECT}|(?! not ).*\\bmode\\b)|${END})`,
  // "use @ for this", "switch to @"
  `${LEAD}(?!.*\\b(?:when|if|while|once|after|before)\\b)${START} (?:the )?@${NEXT}`,
  // "fix the login bug in @"
  `${LEAD}(?:fix|solve|resolve|finish|complete|do|handle|implement|build|refactor|migrate|rewrite|continue|ulw|ultrawork) (?!.*\\b(?:when|if|while|that|which)\\b)(?:.* )?(?:in|with|using) @${END}`,
  // but not "화면을 @로 바꿔줘"
  `${KO_WITH}(?<!(?:을|를) @로(?= (?:바꿔|변경|설정|전환|표시|해)))`,
  `^${KO_RUN}`,
);

/** Further calls with a name that only OMA uses. */
const CALLS_OF_OWN_NAMES = patterns(
  // "@ the auth feature"
  `${LEAD}@(?!,|${MENTION})`,
  // "use @ …", "fix the bug, then use @"
  `(?:${LEAD}|[,;] |\\b(?:and|then|so) )(?:${START}|enable|activate|turn on) (?:the )?@(?!${MENTION})`,
  // "finish it with @ and push", but not "there is a problem with @"
  `${LEAD}(?!${SUBJECT}).* (?<!\\b(?:problem|issue|trouble|wrong|bug|error|done|finished)s? )(?:in|with|using) @${NEXT}`,
  KO_WITH,
  ` ${KO_RUN}`,
  // ja, zh
  "@ ?(?:で(?![すはものあな])|を(?:使|起動|実行|開始))",
  "(?<!(?:不|别|没|勿)(?:要|再|能)?)(?:使用|(?<!使)用|启动|开启|运行|进入|切换到) ?@",
  // es, fr, de, pt, ru, nl, pl
  "(?:^| )(?<!(?:^| )(?:no|não|nie|не) )(?:usa|utiliza|inicia|ejecuta|utilise|lance|nutze|benutze|verwende|starte|используй|запусти|gebruik|użyj|uruchom) (?:el |le |o |den |de )?(?:modo |mode )?@",
  " (?:con|avec|mit|com|met|с|z) (?:modo |mode )?@[\\s.!]*$",
);

// "ultrawork mode", "ultrawork 모드": the word belongs to the name.
const TAIL =
  /^\s?(?:mode|workflow|모드|워크플로우|モード|ワークフロー|模式|工作流)(?![\w-])/;

/**
 * Whether a sentence calls `workflow`, whose name stands between `before` and
 * `after`.
 */
export function callsWorkflow(
  workflow: string,
  before: string,
  after: string,
): boolean {
  const plain = (text: string) =>
    text.replaceAll("@", " ").replace(/\s+/g, " ");
  const sentence = `${plain(before).replace(/^[^\p{L}\p{N}]+/u, "")}@${plain(after.replace(TAIL, "")).trimEnd()}`;
  return (
    CALLS.some((call) => call.test(sentence)) ||
    (workflow !== "work" &&
      CALLS_OF_OWN_NAMES.some((call) => call.test(sentence)))
  );
}
