/**
 * oh-my-agent — tells a message that ends or pauses the running workflow from
 * one that asks for something else.
 *
 * "stop" ends it, and "wait" pauses it until the next message: they say nothing
 * else. A message may also begin with that wish and ask for a last step: "stop
 * and commit". "Stop the dev server and commit" does not.
 */

import embeddedTriggers from "./triggers.json" with { type: "json" };

/** Phrases that call the workflow finished, whoever writes them. */
export const DEACTIVATION_PHRASES: Record<string, string[]> = {
  en: ["workflow done", "workflow complete", "workflow finished"],
  ko: ["워크플로우 완료", "워크플로우 종료", "워크플로우 끝"],
  ja: ["ワークフロー完了", "ワークフロー終了"],
  zh: ["工作流完成", "工作流结束"],
  es: ["flujo completado", "flujo terminado"],
  fr: ["flux terminé", "flux complété"],
  de: ["workflow abgeschlossen", "workflow fertig"],
  pt: ["fluxo concluído", "fluxo terminado"],
  ru: ["воркфлоу завершён", "рабочий процесс завершён"],
  nl: ["workflow voltooid", "workflow klaar"],
  pl: ["workflow zakończony", "workflow ukończony"],
};

/** Whether a message calls the workflow done, and does not merely stop it. */
export function callsWorkflowDone(message: string): boolean {
  const text = message.normalize("NFKC").toLowerCase();
  return Object.values(DEACTIVATION_PHRASES)
    .flat()
    .some((phrase) => text.includes(phrase));
}

/** Pattern sources, one alternative per word. */
interface Words {
  end: string;
  wait: string;
  /** May stand beside the words above. */
  beside: string;
  /** Joins the wish to the last step. */
  and: string;
  /** Asks for a last step: opens the rest, in ko, ja and zh anywhere in it. */
  last: string;
}

const WORDS: Record<string, Words> = {
  en: {
    end: "stop|cancel|quit|abort|halt|exit|end|enough|turn off|done|finished",
    wait: "wait|hold on|hang on|pause|(?:give me )?(?:a|one) (?:moment|second|sec|minute|min)",
    beside:
      "please|ok|okay|no|now|just|it|this|that's|that|the|all|everything|here|right|on|for|for me|today|work|working|workflow|mode|task|let's|we're|i'm|can you|could you|will you|would you|you can|great|thanks|hey|actually",
    and: "and|then|so",
    last: "commit(?! messages?\\b)|push|summari[sz]e|sum up|recap|report|tell me|show me|give me|explain|hand (?:it |this )?(?:over|off)|wrap up|clean up|revert|roll back|(?:write|make|create|open|leave) (?:me )?(?:an?|the|your|some) (?:(?:short|brief|quick|final|draft) )?(?:summary|report|handoff|handover|notes?|pr|pull request|commit)",
  },
  ko: {
    // "완료" says that it is over, "완료해줘" asks to finish the work.
    end: "그만|취소|중단|중지|종료|멈춰|멈추|스톱|스탑|여기까지|해제|꺼|끄|끝내자|끝|완료(?! ?[해하할])|이제 (?:다 )?됐(?:어|다|습니다)|stop|cancel",
    wait: "잠깐|잠시|기다려|대기|일시 ?(?:정지|중지|중단)|멈춰 ?봐",
    beside:
      "이제|제발|일단|그냥|지금|바로|당장|여기서|작업|워크플로우|워크플로|모드|전부|모두|좋아|오케이|고마워|됐어|아니|하자|할게|하세요|하고|해도|해|줘|주세요|줄래|두고|두자|둬|돼요|돼|됩니다|있어|봐|보자|이거|이것|오늘은|오늘|났어|났다|이|자|고|요|을|를|은|는|도|만|좀|다|야|workflow|mode",
    and: "고|해|줘|자|요|됐어|멈춰",
    last: "(?:커밋|commit|푸시|push|정리|요약|설명|저장|기록|마무리|인계|롤백)(?:만|도|좀|부터|까지| )*[해하남]|보고해|보고서|알려|보여|말해|남겨|넘겨|되돌려|원래대로|pr(?:을|만|로| |하나)*(?:만들|올려|열어|생성|날려)",
  },
  ja: {
    end: "やめて|やめよう|止めて|とめて|中止|キャンセル|ストップ|停止|終了|終わり|おしまい|もういい|ここまでに|完了(?![しさす])",
    wait: "待って|待った|一時停止|一旦|いったん|ちょっと|少し",
    beside:
      "ワークフロー|モード|作業|もう|ここで|今すぐ|今日は|全部|これ|それ|して|しよう|ください|お願いします|です|よ|ね|を|は",
    and: "て",
    last: "コミット|プッシュ|まとめ|要約|報告|教えて|見せて|説明|元に戻し|prを",
  },
  zh: {
    end: "停止|停下来|停下|停|取消|终止|中止|结束|退出|算了|到此为止|够了|完成(?=了|[\\s.!]*$)",
    wait: "等一下|等一等|等等|等会|稍等|暂停|停一下|停一停|先停",
    beside:
      "工作流|模式|任务|请|先|现在|马上|全部|这个|这里|就|到|吧|了|一下|好的|好|把|它",
    and: "并|然后|再|来",
    last: "提交|推送|总结|汇报|报告|告诉我|给我看|说明|整理|回滚|还原|[开提建](?:一?个)? ?pr",
  },
  es: {
    end: "para|detente|detén|cancela|termina|basta|alto|suficiente|listo|hecho|terminado|ya está|stop",
    wait: "espera|un momento|un segundo|un minuto|pausa|aguarda",
    beside:
      "el|la|lo|por favor|ahora|por hoy|flujo|de trabajo|esto|eso|todo|aquí|ya|ok",
    and: "y|luego",
    last: "commitea|sube|resume|informa|dime|muéstrame|explica|revierte|(?:haz|crea|abre|escribe|dame) (?:una? |el |la )?(?:commit|push|pr|pull request|resumen|informe)",
  },
  fr: {
    end: "arrête|arrêtez|annule|annulez|assez|ça suffit|terminé|fini|stop",
    wait: "attends|attendez|un instant|un moment|une seconde|une minute|pause|patiente",
    beside:
      "le|la|ça|cela|c'est|tout|maintenant|s'il te plaît|s'il vous plaît|flux|de travail|workflow|ici|pour aujourd'hui|ok",
    and: "et|puis",
    last: "commit|commite|pousse|résume|récapitule|dis-moi|montre-moi|explique|(?:fais|crée|ouvre|écris|donne-moi) (?:une? |le |la )?(?:commit|push|pr|pull request|résumé|rapport)",
  },
  de: {
    end: "stopp|stop|halt|abbrechen|brich|beende|beenden|aufhören|hör auf|genug|reicht|schluss|fertig",
    wait: "warte|moment|sekunde|minute|pause|pausiere|kurz",
    beside:
      "den|das|es|ab|bitte|jetzt|sofort|alles|workflow|hier|mal|einen|eine|damit|für heute|danke|ok",
    and: "und|dann",
    last: "commit|committe|push|pushe|fass|fasse|berichte|sag mir|zeig mir|erklär|erkläre|(?:mach|mache|erstelle|schreib|schreibe|öffne|gib mir) (?:einen? |ein |den |die )?(?:commit|push|pr|pull request|zusammenfassung|bericht)",
  },
  pt: {
    end: "pare|para|cancele|cancela|encerre|chega|basta|pronto|feito|terminado|stop",
    wait: "espere|espera|aguarde|um momento|um segundo|um minuto|pausa|pause",
    beside: "o|isso|tudo|agora|por hoje|por favor|fluxo|de trabalho|aqui|ok",
    and: "e|depois",
    last: "commita|commite|suba|resuma|informe|me diga|me mostre|explique|reverta|(?:faça|faz|crie|abra|escreva|me dê) (?:uma? |[oa] )?(?:commit|push|pr|pull request|resumo|relatório)",
  },
  ru: {
    end: "стоп|остановись|останови|остановите|отмени|отмена|прекрати|хватит|достаточно|готово",
    wait: "подожди|подождите|погоди|постой|стой|минутку|секунду|пауза",
    beside:
      "воркфлоу|рабочий процесс|это|всё|все|сейчас|пожалуйста|здесь|работу|на сегодня|одну|ок",
    and: "и|затем|потом",
    last: "закоммить|запушь|подведи итог|подытожь|расскажи|покажи|объясни|откати|(?:сделай|создай|открой|напиши) (?:коммит|пуш|commit|pr|pull request|отчёт|отчет)",
  },
  nl: {
    end: "stop|stoppen|annuleer|beëindig|genoeg|klaar",
    wait: "wacht|moment|momentje|seconde|minuut|pauze|pauzeer",
    beside:
      "de|het|dit|workflow|nu|alles|alsjeblieft|hier|ermee|even|een|voor vandaag|ok",
    and: "en|dan",
    last: "commit|push|vat|rapporteer|vertel|laat me|laat zien|leg uit|(?:maak|schrijf|open|geef me) (?:een |de )?(?:commit|push|pr|pull request|samenvatting|verslag)",
  },
  pl: {
    end: "stop|zatrzymaj|przestań|anuluj|zakończ|przerwij|dość|wystarczy|koniec|gotowe",
    wait: "czekaj|poczekaj|zaczekaj|chwila|chwilę|chwileczkę|moment|sekundę|pauza|wstrzymaj",
    beside:
      "workflow|to|teraz|wszystko|proszę|tutaj|się|pracę|na dziś|na razie|ok",
    and: "i|potem",
    last: "zacommituj|wypchnij|podsumuj|powiedz mi|pokaż|wyjaśnij|cofnij|(?:zrób|utwórz|otwórz|napisz|daj mi) (?:commit|commita|push|pr|pull request|podsumowanie|raport)",
  },
};

/** The workflows' own names, and what else people call one. */
const NAMES = Object.values(embeddedTriggers.workflows)
  .flatMap(({ keywords }) => Object.values(keywords).flat())
  .join("|");
const COMMON_NAMES =
  "workflow|워크플로우?|ワークフロー|工作流|flujo|flux|fluxo|воркфлоу|рабочий процесс";

/** The work goes on: "stop here, commit and continue with step 3". */
const GOES_ON =
  /contin|go on|keep going|carry on|resume work|proceed|next (?:step|task|phase|one)|계속|이어서|진행(?! ?[상한된률])|다음 ?(?:단계|작업|거|걸|일|으로)|続け|次の|继续|下一|sigue|siga|poursui|prossig|weiter|продолж|verder|kontynu|dalej/;

const PUNCTUATION = String.raw`[\s,.!:;~、。…"'“”‘]+`;

function buildPatterns() {
  return Object.entries(WORDS).map(([language, words]) => {
    // Korean, Japanese and Chinese join particles and endings to the word.
    const joined = ["ko", "ja", "zh"].includes(language);
    const word = (...sources: string[]) =>
      joined
        ? `(?:${sources.join("|")})`
        : `(?<![\\p{L}\\p{N}])(?:${sources.join("|")})(?![\\p{L}\\p{N}])`;
    const end = [...(DEACTIVATION_PHRASES[language] ?? []), words.end].join(
      "|",
    );
    return {
      wait: new RegExp(word(words.wait), "u"),
      wish: new RegExp(word(end, words.wait), "gu"),
      known: new RegExp(
        `${word(end, words.wait, NAMES, COMMON_NAMES, words.and, words.beside)}|${PUNCTUATION}`,
        "gu",
      ),
      and: new RegExp(`${word(words.and)}|[,.!:;、。\\n]`, "u"),
      last: new RegExp(joined ? words.last : `^${word(words.last)}`, "u"),
    };
  });
}

// Built at the first use: every hook loads this module, few read the patterns.
let patterns: ReturnType<typeof buildPatterns> | undefined;

/** How far into a message the wish and its last step may reach. */
const MESSAGE_LIMIT = 200;

export interface StopWish {
  kind: "end" | "wait";
  /** What the message asks for beside it; empty when it says nothing else. */
  rest: string;
}

/**
 * The wish to end or pause the workflow, or null. All languages count, whatever
 * the configured one is: users prompt in the language they think in.
 */
export function stopWish(message: string): StopWish | null {
  let text = message.normalize("NFKC").toLowerCase().replaceAll("’", "'");
  // "workflow done?" asks, but "can you stop?" and "그만해줄래?" do not.
  if (/^\s*(?:can|could|will|would) you |줄래/.test(text))
    text = text.replaceAll("?", " ");
  const head = text.slice(0, MESSAGE_LIMIT);

  patterns ??= buildPatterns();
  for (const { wait, wish, known, and, last } of patterns) {
    let length = 0;
    for (const match of head.matchAll(known)) {
      if (match.index !== length) break;
      length += match[0].length;
    }
    const opening = head.slice(0, length);
    const wishes = [...opening.matchAll(wish)];
    const latest = wishes.at(-1);
    if (!latest) continue;
    const kind = wait.test(opening) ? "wait" : "end";
    if (length === text.length) return { kind, rest: "" };

    // "stop the commit" and "그만 커밋해" are about the commit.
    const joint = and.exec(opening.slice(latest.index));
    if (!joint) continue;
    const start =
      latest.index + Math.max(latest[0].length, joint.index + joint[0].length);
    const step = head.slice(length);
    if (
      new RegExp(NAMES, "u").test(opening) ||
      // "stop, the workflow file has a typo" may speak of another workflow.
      new RegExp(COMMON_NAMES, "u").test(opening.slice(0, start)) ||
      (last.test(step) && !GOES_ON.test(step))
    )
      return { kind, rest: text.slice(start).trim() };
  }
  return null;
}
