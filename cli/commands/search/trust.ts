import { httpFetch } from "./http.js";

/**
 * Trust scoring — hybrid of static registry + heuristics + Tranco ranking.
 * This module is the single source of truth for domain trust scores;
 * `oma-search` resources/source-provenance.md documents how agents use it. Tranco provides a
 * popularity prior for unknown domains, capped below the verified threshold.
 */

export type TrustLevel =
  "verified" | "official" | "community" | "external" | "unknown";

export interface TrustScore {
  domain: string;
  level: TrustLevel;
  score: number | null;
  tags: string[];
  source: "registry" | "heuristic" | "tranco";
  rank?: number;
}

/** Known domains by level, score and tags. */
const REGISTRY: [TrustLevel, number, string[], string[]][] = [
  ["verified", 0.95, ["code-host"], ["github.com", "gitlab.com"]],
  [
    "verified",
    0.95,
    ["lang-docs"],
    [
      "docs.github.com",
      "developer.mozilla.org",
      "typescriptlang.org",
      "react.dev",
      "go.dev",
      "rust-lang.org",
      "python.org",
      "nodejs.org",
    ],
  ],
  ["verified", 0.9, ["vendor", "lang-docs"], ["nextjs.org"]],
  ["verified", 0.9, ["vendor"], ["vercel.com"]],
  ["community", 0.7, ["qna"], ["stackoverflow.com", "stackexchange.com"]],
  [
    "verified",
    0.95,
    ["standards"],
    ["w3.org", "tc39.es", "ietf.org", "datatracker.ietf.org", "owasp.org"],
  ],
  ["external", 0.4, ["blog"], ["dev.to"]],
  ["external", 0.35, ["blog"], ["medium.com", "hashnode.com", "substack.com"]],
  ["external", 0.3, ["blog", "kr"], ["velog.io", "tistory.com"]],
  ["external", 0.3, ["tutorial"], ["w3schools.com", "geeksforgeeks.org"]],
  ["external", 0.45, ["tutorial"], ["freecodecamp.org", "baeldung.com"]],
  [
    "verified",
    0.9,
    ["registry"],
    ["npmjs.com", "pypi.org", "crates.io", "pub.dev"],
  ],
  ["community", 0.65, ["news"], ["news.ycombinator.com"]],
  ["community", 0.55, ["forum"], ["reddit.com"]],
  ["community", 0.75, ["encyclopedia"], ["wikipedia.org"]],
  ["verified", 0.9, ["academic"], ["arxiv.org"]],
  ["verified", 0.95, ["academic"], ["doi.org"]],
];

function registryLookup(host: string): TrustScore | null {
  for (const domain of [host, host.replace(/^www\./, "")]) {
    for (const [level, score, tags, domains] of REGISTRY) {
      if (domains.includes(domain)) {
        return { domain, level, score, tags: [...tags], source: "registry" };
      }
    }
  }
  return null;
}

function heuristic(domain: string): TrustScore | null {
  const tld = domain.split(".").pop();
  if (tld === "gov" || tld === "edu" || tld === "mil") {
    return {
      domain,
      level: "verified",
      score: 0.9,
      tags: ["institution"],
      source: "heuristic",
    };
  }
  if (/\.gov\.[a-z]{2}$/.test(domain) || /\.ac\.[a-z]{2}$/.test(domain)) {
    return {
      domain,
      level: "verified",
      score: 0.85,
      tags: ["institution"],
      source: "heuristic",
    };
  }
  if (/^docs\./.test(domain) || /\.docs\./.test(domain)) {
    return {
      domain,
      level: "verified",
      score: 0.9,
      tags: ["docs-subdomain"],
      source: "heuristic",
    };
  }
  if (/^developers?\./.test(domain)) {
    return {
      domain,
      level: "verified",
      score: 0.85,
      tags: ["dev-portal"],
      source: "heuristic",
    };
  }
  return null;
}

// Domains arrive from externally-parsed URL hostnames; only well-formed public
// FQDNs may be interpolated into the Tranco request (SSRF guard).
const FQDN_RE =
  /^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?(\.[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)+$/i;
const PRIVATE_HOST_RE =
  /^(localhost|127\.|0\.|10\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.|169\.254\.)/i;

export function isSafePublicDomain(domain: string): boolean {
  return (
    domain.length <= 253 &&
    FQDN_RE.test(domain) &&
    !PRIVATE_HOST_RE.test(domain)
  );
}

async function trancoRank(domain: string): Promise<TrustScore | null> {
  if (!isSafePublicDomain(domain)) return null;
  try {
    const resp = await httpFetch(
      `https://tranco-list.eu/api/ranks/domain/${encodeURIComponent(domain)}`,
      { timeoutMs: 5000 },
    );
    if (!resp.ok) return null;
    const data = JSON.parse(resp.text) as {
      ranks?: Array<{ rank: number }>;
    };
    const rank = data.ranks?.[0]?.rank;
    if (!rank) return null;
    const score = rank < 10_000 ? 0.6 : rank < 100_000 ? 0.4 : 0.2;
    return {
      domain,
      level: rank < 10_000 ? "community" : "external",
      score,
      tags: ["tranco"],
      source: "tranco",
      rank,
    };
  } catch {
    return null;
  }
}

export async function trustScore(domain: string): Promise<TrustScore> {
  const direct = registryLookup(domain);
  if (direct) return direct;
  const heuristicHit = heuristic(domain);
  if (heuristicHit) return heuristicHit;
  const remote = await trancoRank(domain);
  if (remote) return remote;
  return {
    domain,
    level: "unknown",
    score: null,
    tags: [],
    source: "heuristic",
  };
}
