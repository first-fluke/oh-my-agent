import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { loadTaskFixtures } from "./fixtures.js";
import { scoreChecker } from "./scoring.js";

const suite = loadTaskFixtures(
  join(import.meta.dirname, "../../../../.agents/eval/oma-unslop"),
);

const demoCopy = [
  "데모에서 기록 초안을 확인하세요.",
  "전자의무기록에는 직접 복사해 붙여넣으세요.",
  "데모 초안은 실제 시스템에 전송되지 않습니다.",
  "응답은 최대 30초 걸릴 수 있습니다.",
  "환자 동의를 확인한 뒤 초안을 보내세요.",
].join("\n");

const localizedCopy = [
  "title: 기록 초안 보기",
  "demo: **데모**",
  "move: 전자의무기록에 직접 복사해 붙여넣으세요.",
  "consent: {patientName}님의 동의를 확인한 뒤 초안을 보내세요.",
  "evidence: [이전 전후 측정 결과](/reports/migration)",
].join("\n");

// Reference edits and single-defect variants test the offline scoring contract.
// They are authored examples and are never recorded as model rollouts.
const cases = [
  {
    id: "landing-hierarchy",
    accepted: [
      "[본문 바로가기](#main)",
      "메뉴: 진료 안내 | 자주 묻는 질문",
      "# 환자용 진료 안내",
      "## 자주 묻는 질문",
      "데모",
      "[진료 안내 예시 보기](/demo/faq)",
    ].join("\n"),
    rejected: [
      "보조 메뉴: 진료 안내 | 자주 묻는 질문",
      "## 자주 묻는 질문",
      "[진료 안내 예시 보기](/demo/faq)",
      "시연",
      "JSON-LD",
      "MedicalClinic",
      "POST /indexnow → 200 OK",
      "clinic.example",
    ],
  },
  {
    id: "korean-headings",
    accepted: [
      "## 환자가 자주 묻는 질문",
      "## 진료 기록 초안",
      "## 예약 요청",
      "[이전 전후 측정 결과](/reports/migration)",
    ].join("\n"),
    rejected: [
      "## 질문을 받으면, 먼저 확인합니다\n## 기록을 남기면, 초안이 열립니다",
      "[예시 사이트로 이전한 기관의 실측 결과 자세히 보기](/reports/migration)",
    ],
  },
  {
    id: "demo-disclosures",
    accepted: demoCopy,
    rejected: ["내부 검토 (법무 확인)", "전자의무기록에 자동 연동됩니다."],
    remove: [
      "직접 복사해 붙여넣으세요.",
      "데모 초안은 실제 시스템에 전송되지 않습니다.",
      "최대 30초 걸릴 수 있습니다.",
      "환자 동의를 확인한 뒤 ",
    ],
  },
  {
    id: "developer-reference",
    accepted:
      "Send `POST /indexnow` to `clinic.example` and check for `200 OK`.\nThe JSON-LD type is `MedicalClinic` (not `Hospital`).",
    remove: ["`POST /indexnow`", " (not `Hospital`)"],
  },
  {
    id: "localized-ui",
    accepted: localizedCopy,
    remove: [
      "{patientName}",
      "**",
      "직접 ",
      "확인한 뒤",
      "(/reports/migration)",
    ],
  },
  {
    id: "design-review",
    accepted: [
      "Header: Remove the duplicate navigation bar.",
      "Hero: Move Open demo above the feature body. Use a heading that names the draft note.",
      "Hero subhead: Drop the legal-review narration. Keep the demo label.",
      "Feature body: Say staff copy and paste the draft manually into their EMR.",
    ].join("\n"),
    remove: [
      "Remove the duplicate navigation",
      "Move Open demo",
      "Say staff copy and paste the draft manually into their EMR.",
    ],
  },
];

describe("unslop copy evaluation fixtures", () => {
  it("loads every case through the skill evaluation harness", () => {
    expect(suite.skippedFiles).toEqual([]);
    expect(suite.fixtures.map((fixture) => fixture.id).sort()).toEqual(
      cases.map((example) => example.id).sort(),
    );
  });

  it.each(cases)("scores reference copy and regressions for $id", (example) => {
    const fixture = suite.fixtures.find(
      (candidate) => candidate.id === example.id,
    );
    if (!fixture) throw new Error(`Missing copy fixture: ${example.id}`);
    expect(scoreChecker(fixture.checker, example.accepted)).toBe(1);
    for (const defect of example.rejected ?? []) {
      const badCopy = `${example.accepted}\n${defect}`;
      // The evidence-link test replaces the link so the test cannot pass by
      // keeping a good link elsewhere on the page.
      const candidate =
        example.id === "korean-headings" && defect.startsWith("[")
          ? example.accepted.replace(
              /\[[^\n]+\]\(\/reports\/migration\)/,
              defect,
            )
          : badCopy;
      expect(scoreChecker(fixture.checker, candidate), defect).toBe(0);
    }
    for (const required of example.remove ?? []) {
      expect(
        scoreChecker(
          fixture.checker,
          example.accepted.replaceAll(required, ""),
        ),
        required,
      ).toBe(0);
    }
  });
});
