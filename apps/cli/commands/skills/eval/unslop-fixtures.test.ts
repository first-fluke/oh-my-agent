import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { loadTaskFixtures } from "./fixtures.js";
import { scoreChecker } from "./scoring.js";

const suite = loadTaskFixtures(
  join(import.meta.dirname, "../../../../../.agents/eval/oma-unslop"),
);

// Reference edits and single-defect variants test the offline scoring contract
// of the tasks that need no judge.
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
    id: "developer-reference",
    accepted:
      "Send `POST /indexnow` to `clinic.example` and check for `200 OK`.\nThe JSON-LD type is `MedicalClinic` (not `Hospital`).",
    remove: ["`POST /indexnow`", " (not `Hospital`)"],
  },
];

describe("unslop copy evaluation fixtures", () => {
  it("covers every task that is scored without a judge", () => {
    expect(
      suite.fixtures
        .filter((fixture) => fixture.checker.type !== "judge")
        .map((fixture) => fixture.id)
        .sort(),
    ).toEqual(cases.map((example) => example.id).sort());
  });

  it.each(cases)("scores reference copy and regressions for $id", (example) => {
    const fixture = suite.fixtures.find(
      (candidate) => candidate.id === example.id,
    );
    if (!fixture) throw new Error(`Missing copy fixture: ${example.id}`);
    expect(scoreChecker(fixture.checker, example.accepted)).toBe(1);
    for (const defect of example.rejected ?? []) {
      expect(
        scoreChecker(fixture.checker, `${example.accepted}\n${defect}`),
        defect,
      ).toBe(0);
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
