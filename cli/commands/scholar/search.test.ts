import { afterEach, describe, expect, it, vi } from "vitest";
import { runSearch } from "./search.js";

/** Answers each provider with its own records and remembers what was asked. */
function stubProviders({
  knows = [] as string[],
  openalex = [] as Array<[title: string, year: number]>,
  s2 = [] as string[],
}) {
  const asked: URL[] = [];
  vi.stubGlobal("fetch", async (input: string) => {
    const url = new URL(input);
    asked.push(url);
    const body = url.hostname.includes("knows")
      ? { results: knows.map((title) => ({ title, year: 2026 })) }
      : url.hostname.includes("openalex")
        ? {
            results: openalex.map(([title, publication_year]) => ({
              title,
              publication_year,
            })),
          }
        : { data: s2.map((title) => ({ title })) };
    return new Response(JSON.stringify(body));
  });
  return asked;
}

afterEach(() => {
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
});

describe("runSearch", () => {
  it("finds older papers although knows.academy has a hit", async () => {
    const asked = stubProviders({
      knows: ["The Structural Bite of Minimum Wages, Part I"],
      openalex: [
        ["The structural bite of minimum wages, part I.", 2026],
        ["The Structural Bite of Minimum Wages, Part II", 2025],
        ["Minimum Wage Employment Effects", 2019],
      ],
    });

    const result = await runSearch({ query: "minimum wage" });

    expect(result.results.map((hit) => [hit.source, hit.title])).toEqual([
      ["knows.academy", "The Structural Bite of Minimum Wages, Part I"],
      ["openalex", "The Structural Bite of Minimum Wages, Part II"],
      ["openalex", "Minimum Wage Employment Effects"],
    ]);
    expect(result.fallback).toBe("openalex");
    expect(asked.map((url) => url.hostname)).not.toContain(
      "api.semanticscholar.org",
    );
  });

  it("asks Semantic Scholar when OpenAlex has nothing", async () => {
    stubProviders({ knows: ["A 2026 paper"], s2: ["An older paper"] });

    const result = await runSearch({ query: "older" });

    expect(result.results.map((hit) => hit.title)).toEqual([
      "A 2026 paper",
      "An older paper",
    ]);
    expect(result.fallback).toBe("semanticscholar");
  });

  it("sends OpenAlex no e-mail address", async () => {
    vi.stubEnv("OPENALEX_EMAIL", "reader@example.org");
    const asked = stubProviders({ openalex: [["A paper", 2020]] });

    await runSearch({ query: "paper" });

    const openalex = asked.find((url) => url.hostname === "api.openalex.org");
    expect(openalex?.searchParams.get("search")).toBe("paper");
    expect(openalex?.searchParams.has("mailto")).toBe(false);
  });
});
