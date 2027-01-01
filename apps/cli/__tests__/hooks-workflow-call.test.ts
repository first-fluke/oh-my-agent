import { describe, expect, it } from "vitest";
import { calledWorkflow } from "../../../.agents/hooks/core/keyword-detector.ts";

/** The prompts that do not call the workflow they stand beside. */
function wronglyRouted(prompts: string[], workflow?: string) {
  return prompts
    .map((prompt) => ({ prompt, called: calledWorkflow(prompt)?.workflow }))
    .filter(({ called }) => called !== workflow);
}

describe("a workflow starts only when it is called", () => {
  it("in English", () => {
    expect(
      wronglyRouted(
        [
          "ultrawork",
          "ulw",
          "ultrawork the auth feature",
          "ultrawork: add rate limiting",
          "can you ultrawork this?",
          "use ultrawork for this",
          "Let's do ulw for this feature since it touches two modules.",
          "please use ultrawork and finish the migration",
          "fix it with ultrawork",
          "finish the migration in ultrawork mode",
          "fix the login bug, then use ultrawork for the refactor",
          "with ultrawork, fix the login bug",
          "fix all failing tests. ultrawork",
          "Why is CI red? ultrawork a fix for the login test",
          "Implement the spec below with ultrawork:\n- a\n- b",
        ],
        "ultrawork",
      ),
    ).toEqual([]);
    expect(
      wronglyRouted(
        [
          "work mode",
          "work mode: fix the login bug",
          "in work mode, fix the login bug",
          "fix the login bug in work mode",
          "Switch to work mode for this refactor.",
          "use the work workflow for this",
          "Let's do this in work mode",
          "please use work mode and finish the migration",
        ],
        "work",
      ),
    ).toEqual([]);
    expect(
      wronglyRouted(
        [
          "OMA mode: fix the login bug",
          "oma mode fix the login bug",
          "switch to oma mode",
          "Finish the release with oma-mode",
          "use oma-mode, not ultrawork",
        ],
        "oma-mode",
      ),
    ).toEqual([]);
  });

  it("in Korean", () => {
    expect(
      wronglyRouted(
        [
          "ultrawork로 로그인 기능 구현해줘",
          "ultrawork로 해줄래?",
          "왜 실패하는지 ultrawork로 고쳐줘",
          "이거 ultrawork 돌려줘",
          "ultrawork 써서 고쳐줘",
          "ultrawork로 한 번 더 고쳐줘",
          "로그인 버그 고쳐줘 ultrawork로",
          "work 모드 말고 ultrawork로 해줘",
          "울트라워크로 해줘",
        ],
        "ultrawork",
      ),
    ).toEqual([]);
    expect(
      wronglyRouted(
        [
          "work mode로 고쳐줘",
          "work 모드로 로그인 버그 고쳐줘",
          "로그인 버그를 work 모드로 고쳐줘",
          "work모드로 고쳐줘",
          "work 모드 켜줘",
          "work 모드로 바꿔줘",
          "work 워크플로우로 진행해줘",
        ],
        "work",
      ),
    ).toEqual([]);
    expect(
      wronglyRouted(
        [
          "oma mode로 해줘",
          "oma 모드로 해줘",
          "oma모드로 해줘",
          "oma-mode 켜고 로그인 버그 고쳐줘",
        ],
        "oma-mode",
      ),
    ).toEqual([]);
  });

  it("in other languages", () => {
    expect(
      wronglyRouted(
        [
          "ログインのバグをultraworkで直して",
          "ultraworkを使ってログインを直して",
          "用 ultrawork 修复登录问题",
          "启动 ultrawork",
          "corrige el login con ultrawork",
          "utilise ultrawork pour corriger ça",
          "nutze ultrawork für das Login",
          "corrija o login com ultrawork",
          "используй ultrawork для этого",
          "gebruik ultrawork hiervoor",
          "zrób to z ultrawork",
        ],
        "ultrawork",
      ),
    ).toEqual([]);
  });

  it("not when the name is a word of the user's own project", () => {
    expect(
      wronglyRouted([
        "Add a work mode toggle to the settings screen",
        "The motor has a low power work mode, add it to the enum",
        "Rename work mode to focus mode",
        "Use the work mode enum in the settings screen",
        "When the timer starts, switch to work mode",
        "Add a button to switch to work mode",
        "The app is stuck in work mode",
        "Hide the sidebar in work mode",
        "Work mode is too dark",
        "Add focus mode, work mode, and sleep mode",
        "in work mode, the header is dark",
        "설정 화면에 work mode 버튼 추가해줘",
        "work mode로 전환하는 버튼 추가해줘",
        "work 모드로 바꾸는 토글 넣어줘",
        "work 모드일 때 알림 꺼줘",
        "기본값을 work mode로 설정해줘",
        "화면을 work 모드로 바꿔줘",
        "network 모드로 바꿔줘",
      ]),
    ).toEqual([]);
  });

  it("not when the sentence is about the workflow", () => {
    expect(
      wronglyRouted([
        "Delete the oma-mode state file",
        "Add ultrawork to the docs",
        "ultrawork is broken, fix the hook",
        "ultrawork stopped halfway",
        "ultrawork state file is still there, delete it",
        "We use ultrawork in our team",
        "don't use ultrawork for this",
        "fix it without ultrawork",
        "There is a problem with ultrawork",
        "When I use ultrawork the tests are skipped",
        "Is ultrawork slower than work mode?",
        "oma-mode 상태 파일 지워줘",
        "ultrawork가 너무 느려",
        "ultrawork 말고 그냥 고쳐줘",
        "ultrawork로 하지 말고 그냥 고쳐줘",
        "ultrawork로 만든 파일 지워줘",
        "ultrawork로 돌렸더니 실패했어",
        "README에 ultrawork 설명 추가해줘",
        "방금 ultrawork 끝났어",
        "ultraworkは遅い",
        "ultraworkでは動かない",
        "别用 ultrawork",
        "no uses ultrawork",
        "nicht mit ultrawork, bitte normal",
        "не используй ultrawork",
      ]),
    ).toEqual([]);
  });

  it("when work is ordered beside a word that asks to be told", () => {
    expect(
      wronglyRouted(
        [
          "ultrawork로 로그인 버그 고쳐줘. 끝나면 알려줘",
          "ultrawork로 로그인 버그 고쳐주고 결과 알려줘",
          "ultrawork로 고치고 원인 설명해줘",
          "ultrawork 로그인 버그 고쳐줘, 끝나면 알려줘",
          "ultrawork로 해줘, 끝나면 알려줘",
          "ultrawork로 키워드 검색 기능 구현해줘",
          "ultrawork로 알림 트리거 추가해줘",
          "finish the migration with ultrawork and explain the changes",
          "ultrawork fix the flaky test, then explain what was wrong",
          "ultrawork: add rate limiting and describe the changes",
          "ultrawork the migration and tell me about anything odd",
          "ultrawork: add keyword search to the product list",
          "use ultrawork and add the export button, then explain the changes",
        ],
        "ultrawork",
      ),
    ).toEqual([]);
  });

  it("not for a question about the workflow with such a word", () => {
    expect(
      wronglyRouted([
        "ultrawork 알려줘",
        "ultrawork 사용법 알려줘",
        "ultrawork 설명해줘",
        "ultrawork 설명 좀 해줘",
        "ultrawork 끝나면 알려줘",
        "ultrawork로 뭘 할 수 있는지 알려줘",
        "ultrawork로 고치면 뭐가 좋은지 설명해줘",
        "ultrawork로 고쳐줘야 하는지 알려줘",
        "ultrawork 사용법 정리해주고 알려줘",
        "ultrawork 트리거 조건 알려줘",
        "ultrawork 트리거 버그 고쳐줘",
        "explain ultrawork",
        "ultrawork explain",
        "tell me about ultrawork",
        "ultrawork: explain how it works",
        "use ultrawork and explain what it does",
        "add a section that explains how to use ultrawork",
        "fix the page that describes ultrawork",
        "the ultrawork keyword is detected too often",
        "ultrawork trigger conditions, explain them",
      ]),
    ).toEqual([]);
  });

  it("looks at every place of the name, not only at the first", () => {
    expect(
      calledWorkflow(
        "ultrawork stopped halfway yesterday. Use ultrawork for the rest.",
      ),
    ).toEqual({ workflow: "ultrawork", name: "ultrawork", index: 41 });
  });
});
