import { afterEach, describe, expect, it, vi } from "vitest";
import { runCite } from "./cite.js";

/** Answers doi.org with one record and remembers what was asked. */
function stubRegistry(record: Record<string, unknown>, status = 200) {
  const asked: { url: string; accept: string }[] = [];
  vi.stubGlobal("fetch", async (url: string, init: RequestInit) => {
    const headers = init.headers as Record<string, string>;
    asked.push({ url, accept: headers.Accept ?? "" });
    return new Response(JSON.stringify(record), { status });
  });
  return asked;
}

const journal = {
  type: "journal-article",
  title: "Wages &amp; hiring: a <i>BERT</i> study of 50% of firms",
  author: [
    { family: "Azar", given: "José" },
    { family: "Huet-Vaughn", given: "Emiliano" },
    { family: "Wachter", given: "Till", "non-dropping-particle": "von" },
  ],
  "container-title": "Review of Economic Studies",
  issued: { "date-parts": [[2023, 9, 8]] },
  volume: "91",
  issue: "4",
  page: "1843-1883",
  DOI: "10.1093/restud/rdad091",
};

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("runCite", () => {
  it("builds BibTeX from the registry record", async () => {
    const asked = stubRegistry(journal);

    const entry = await runCite({ id: "10.1093/restud/rdad091" });

    expect(entry).toBe(
      [
        "@article{azar2023wages,",
        "  title   = {Wages \\& hiring: a {BERT} study of 50\\% of firms},",
        "  author  = {Azar, José and Huet-Vaughn, Emiliano and von Wachter, Till},",
        "  journal = {Review of Economic Studies},",
        "  year    = {2023},",
        "  volume  = {91},",
        "  number  = {4},",
        "  pages   = {1843--1883},",
        "  doi     = {10.1093/restud/rdad091}",
        "}",
      ].join("\n"),
    );
    expect(asked).toEqual([
      {
        url: "https://doi.org/10.1093/restud/rdad091",
        accept: "application/vnd.citationstyles.csl+json",
      },
    ]);
  });

  it("writes APA and IEEE entries", async () => {
    stubRegistry(journal);
    const id = "https://doi.org/10.1093/restud/rdad091";

    expect(await runCite({ id, style: "apa" })).toBe(
      "Azar, J., Huet-Vaughn, E., & von Wachter, T. (2023). Wages & hiring: a BERT study of 50% of firms. Review of Economic Studies, 91(4), 1843–1883. https://doi.org/10.1093/restud/rdad091",
    );
    expect(await runCite({ id, style: "ieee" })).toBe(
      'J. Azar, E. Huet-Vaughn, and T. von Wachter, "Wages & hiring: a BERT study of 50% of firms," Review of Economic Studies, vol. 91, no. 4, pp. 1843–1883, 2023, doi: 10.1093/restud/rdad091.',
    );
  });

  it("keeps Korean names whole and shortens hyphenated given names", async () => {
    stubRegistry({
      type: "article-journal",
      title: "딥러닝 분산처리 기술동향",
      author: [
        { family: "안신영", given: "" },
        { family: "Kim", given: "Hong-Jik" },
      ],
      DOI: "10.22648/etri.2016.j.310314",
    });
    const id = "10.22648/etri.2016.j.310314";

    expect(await runCite({ id })).toContain(
      "author = {{안신영} and Kim, Hong-Jik}",
    );
    expect(await runCite({ id, style: "apa" })).toBe(
      "안신영, & Kim, H.-J. (n.d.). 딥러닝 분산처리 기술동향. https://doi.org/10.22648/etri.2016.j.310314",
    );
  });

  it("leaves out every field the record does not have", async () => {
    stubRegistry({ type: "article", title: "A preprint" });

    const entry = await runCite({ id: "arXiv:1706.03762v7" });

    expect(entry).toBe(
      [
        "@misc{refpreprint,",
        "  title         = {A preprint},",
        "  eprint        = {1706.03762},",
        "  archivePrefix = {arXiv},",
        "  doi           = {10.48550/arXiv.1706.03762}",
        "}",
      ].join("\n"),
    );
  });

  it("keeps LaTeX math in a BibTeX title", async () => {
    stubRegistry({ title: "Learning $\\beta$-VAE in {R}_n" });

    expect(await runCite({ id: "10.1000/x" })).toContain(
      "{Learning $\\beta$-{VAE} in \\textbraceleft{}R\\textbraceright{}\\_n}",
    );
  });

  it("names a book's publisher and a paper's proceedings", async () => {
    stubRegistry({
      type: "monograph",
      title: "Convex Optimization",
      author: [{ family: "Boyd", given: "Stephen" }],
      publisher: "Cambridge University Press",
      issued: { "date-parts": [[2004]] },
      DOI: "10.1017/cbo9780511804441",
    });
    expect(
      await runCite({ id: "10.1017/CBO9780511804441", style: "ieee" }),
    ).toBe(
      "S. Boyd, Convex Optimization. Cambridge University Press, 2004, doi: 10.1017/cbo9780511804441.",
    );

    stubRegistry({
      type: "proceedings-article",
      title: "Deep Residual Learning",
      author: [{ family: "He", given: "Kaiming" }],
      "container-title": "CVPR",
      page: "770-778",
      publisher: "IEEE",
      issued: { "date-parts": [[2016]] },
      DOI: "10.1109/cvpr.2016.90",
    });
    expect(await runCite({ id: "10.1109/CVPR.2016.90", style: "apa" })).toBe(
      "He, K. (2016). Deep Residual Learning. In CVPR (pp. 770–778). IEEE. https://doi.org/10.1109/cvpr.2016.90",
    );
  });

  it("refuses what it cannot cite", async () => {
    const asked = stubRegistry({}, 404);

    await expect(runCite({ id: "W2147144213" })).rejects.toThrow(
      "cite takes a DOI or arXiv:<id>",
    );
    await expect(runCite({ id: "10.1000/x", style: "mla" })).rejects.toThrow(
      "invalid --style 'mla'",
    );
    expect(asked).toEqual([]);
    await expect(runCite({ id: "10.1000/x" })).rejects.toThrow(
      "no citation record for 10.1000/x at doi.org: HTTP 404",
    );
  });
});
