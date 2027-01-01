import { describe, expect, it } from "vitest";
import {
  DEACTIVATION_PHRASES,
  stopWish,
} from "../../../.agents/hooks/core/workflow-stop.ts";

/** The messages that are not read as `kind`. */
function misread(messages: string[], kind?: "end" | "wait") {
  return messages
    .map((message) => ({ message, kind: stopWish(message)?.kind }))
    .filter((read) => read.kind !== kind);
}

describe("a message ends the running workflow", () => {
  it("with a phrase that calls it finished, in every language", () => {
    expect(misread(Object.values(DEACTIVATION_PHRASES).flat(), "end")).toEqual(
      [],
    );
    expect(Object.keys(DEACTIVATION_PHRASES).sort()).toEqual(
      ["de", "en", "es", "fr", "ja", "ko", "nl", "pl", "pt", "ru", "zh"].sort(),
    );
  });

  it("in English", () => {
    expect(
      misread(
        [
          "stop",
          "STOP!!",
          "please stop",
          "stop, cancel the workflow",
          "cancel it",
          "that’s enough",
          "stop ultrawork",
          "exit work mode",
          "could you stop please?",
          "Workflow Done",
          "workflow done, thanks",
          "done",
          "stop working on this",
        ],
        "end",
      ),
    ).toEqual([]);
  });

  it("in Korean", () => {
    expect(
      misread(
        [
          "그만",
          "그만해",
          "그만해 취소",
          "이제 그만하자",
          "그만해도 돼",
          "이제 됐어",
          "취소",
          "중단해줘",
          "여기서 멈춰",
          "ultrawork 꺼줘",
          "work 모드 종료해줘",
          "워크플로우 취소해줘",
          "그만해줄래?",
          "좋아, 워크플로우 완료",
          "끝",
          "완료",
        ],
        "end",
      ),
    ).toEqual([]);
  });

  it("in other languages", () => {
    expect(
      misread(
        [
          "やめて",
          "ワークフローを終了して",
          "停止",
          "取消工作流",
          "cancela el flujo",
          "arrête tout",
          "beende den workflow",
          "cancele o fluxo",
          "останови это",
          "stop ermee",
          "zatrzymaj to",
        ],
        "end",
      ),
    ).toEqual([]);
  });

  it("and asks for a last step", () => {
    expect(
      misread(
        [
          "stop and commit",
          "Stop. Commit what you have.",
          "stop the workflow and summarize",
          "stop here and open a PR",
          "can you stop and give me a summary?",
          "그만하고 커밋해줘",
          "여기까지만 하고 정리해줘",
          "그만하고 지금까지 한 거 요약해줘",
          "그만해 커밋해줘",
          "やめてコミットして",
          "停下来，提交代码",
          "para y haz un commit",
          "arrête et fais un commit",
          "stopp und mach einen commit",
          "pare e faça o commit",
          "хватит, сделай коммит",
          "stop en maak een commit",
          "stop i zrób commit",
        ],
        "end",
      ),
    ).toEqual([]);
  });

  it("and asks for anything, once it has named the workflow", () => {
    expect(stopWish("Cancel ultrawork, just fix the typo")).toEqual({
      kind: "end",
      rest: "just fix the typo",
    });
    expect(stopWish("ultrawork 그만하고 oma 모드로 이거 고쳐줘")).toEqual({
      kind: "end",
      rest: "oma 모드로 이거 고쳐줘",
    });
  });
});

describe("a message pauses the running workflow", () => {
  it("when it asks the agent to wait", () => {
    expect(
      misread(
        [
          "wait",
          "hold on",
          "pause",
          "just a moment",
          "stop for a moment",
          "wait, show me the diff first",
          "잠깐만",
          "잠깐 멈춰",
          "멈춰봐",
          "잠시만 기다려줘",
          "잠깐, 지금까지 한 거 보여줘",
          "ちょっと待って",
          "等一下",
          "espera",
          "attends",
          "warte mal",
          "espere um momento",
          "подожди",
          "wacht even",
          "czekaj",
        ],
        "wait",
      ),
    ).toEqual([]);
  });
});

describe("a message leaves the running workflow alone", () => {
  it("when it asks for something else", () => {
    expect(
      misread([
        "run the workflow",
        "ultrawork",
        "hello world",
        "",
        "Stop the dev server",
        "Stop the dev server and commit",
        "stop the commit",
        "Add a stop button",
        "cancel the subscription endpoint",
        "Cancel and save buttons are too close together",
        "When the approval workflow completes, send a mail",
        "The workflow completed successfully",
        "Is the workflow done?",
        "Stop, the workflow file has a typo",
        "wait for CI and then merge",
        "Pause, play and stop buttons are missing",
        "취소 버튼 추가해줘",
        "개발 서버를 멈춰줘",
        "워크플로우 완료 화면을 추가해줘",
        "알림 꺼줘",
        "대기열 추가해줘",
        "停止ボタンを追加して",
        "取消按钮不工作",
        `stop ${"stop ".repeat(50)}`,
      ]),
    ).toEqual([]);
  });

  it("when the work goes on", () => {
    expect(
      misread([
        "don't stop",
        "never stop until tests pass",
        "finish the workflow",
        "finish and commit",
        "Stop. Use Postgres instead.",
        "stop, that's wrong. Commit messages must be in English.",
        "stop here, commit and continue with step 3",
        "멈추지 마",
        "이거 취소하지 마",
        "그만 커밋해",
        "작업 완료해줘",
        "끝내고 커밋해줘",
        "이제 작업 끝까지 다 해줘",
        "여기까지 커밋해줘",
        "여기까지 하고 커밋한 다음 계속해",
        "不要停",
        "no pares",
        "nicht aufhören",
      ]),
    ).toEqual([]);
  });
});
