import { tmpdir } from "node:os";
import { join } from "node:path";
import type { AgentVendor } from "../../utils/agent-spawn.ts";
import {
  collectGitContext,
  formatContextForPrompt,
} from "../../utils/git-context.ts";
import {
  type ArticlePlatform,
  buildReviewPrompt,
  buildTranslatePrompt,
  buildWeeklyPrompt,
  QIITA,
  readGuide,
  runArticleAgent,
  TABNEWS,
} from "./articles.ts";
import {
  announceLink,
  generateBlueskyAnnounce,
  prepareAnnouncePrompt,
  publishToBluesky,
} from "./bluesky.ts";
import {
  articleToEnglishDraft,
  fetchDevtoArticle,
  fetchDevtoList,
  generateWeeklyEnglish,
  prepareWeeklyEnglishPrompt,
  publishToDevto,
} from "./devto.ts";
import {
  ensureDraftDir,
  writeBlueskyDraft,
  writeDraft,
  writePrompt,
} from "./drafts.ts";
import type { ArticleDraft, EnglishDraft } from "./types.ts";

export type SnsTarget = "devto" | "qiita" | "tabnews" | "bluesky";

export interface SnsArgs {
  since: string;
  count: number;
  vendor?: AgentVendor;
  force: boolean;
  dryRun: boolean;
  sync: boolean;
  skipReview: boolean;
  articleId?: number;
  targets: Set<SnsTarget>;
}

export function parseSnsArgs(argv: string[]): SnsArgs {
  const args: SnsArgs = {
    since: "1 week ago",
    count: 3,
    force: false,
    dryRun: false,
    sync: false,
    skipReview: false,
    targets: new Set<SnsTarget>(["devto", "qiita"]),
  };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--since" && argv[i + 1]) {
      args.since = argv[i + 1] as string;
      i += 1;
    } else if (arg?.startsWith("--since=")) {
      args.since = arg.slice("--since=".length);
    } else if (arg === "--count" && argv[i + 1]) {
      args.count = Number(argv[i + 1]);
      i += 1;
    } else if (arg?.startsWith("--count=")) {
      args.count = Number(arg.slice("--count=".length));
    } else if (arg === "--article-id" && argv[i + 1]) {
      args.articleId = Number(argv[i + 1]);
      args.sync = true;
      i += 1;
    } else if (arg?.startsWith("--article-id=")) {
      args.articleId = Number(arg.slice("--article-id=".length));
      args.sync = true;
    } else if (arg === "--vendor" && argv[i + 1]) {
      args.vendor = argv[i + 1] as AgentVendor;
      i += 1;
    } else if (arg?.startsWith("--vendor=")) {
      args.vendor = arg.slice("--vendor=".length) as AgentVendor;
    } else if (arg === "--force" || arg === "--publish") {
      args.force = true;
    } else if (arg === "--dry-run") {
      args.dryRun = true;
    } else if (arg === "--sync") {
      args.sync = true;
    } else if (arg === "--skip-review") {
      args.skipReview = true;
    } else if (arg === "--targets" && argv[i + 1]) {
      args.targets = new Set(
        argv[i + 1]?.split(",").map((t) => t.trim() as SnsTarget),
      );
      i += 1;
    } else if (arg?.startsWith("--targets=")) {
      args.targets = new Set(
        arg
          .slice("--targets=".length)
          .split(",")
          .map((t) => t.trim() as SnsTarget),
      );
    }
  }
  if (!Number.isFinite(args.count) || args.count < 1) {
    throw new Error("--count must be a positive integer.");
  }
  if (args.force && args.dryRun) {
    throw new Error("--force and --dry-run cannot be used together.");
  }
  return args;
}

function uploadMode(args: SnsArgs): string {
  if (args.dryRun) return "dry-run (prompts + local files only)";
  if (args.force) return "force (publish publicly)";
  return "draft (upload unpublished drafts)";
}

/** Save the first draft, review it against its source, save and upload it. */
async function finalizeArticle(
  platform: ArticlePlatform,
  label: string,
  draft: ArticleDraft,
  source: string | EnglishDraft,
  args: SnsArgs,
  outDir: string,
): Promise<void> {
  const tag = `${platform.lang}/${platform.id}`;
  const draftPath = writeDraft(outDir, `${label}-draft`, platform.lang, draft);
  console.log(`[${tag} draft] ${draft.title}`);
  console.log(`  md: ${draftPath}`);

  let final = draft;
  if (!args.skipReview) {
    const prompt = buildReviewPrompt(
      platform,
      readGuide(platform, "REVIEW.md"),
      readGuide(platform, "SOUL.md"),
      source,
      draft,
    );
    const promptPath = writePrompt(
      outDir,
      `${label}-${platform.promptPrefix}review`,
      prompt,
    );
    console.log(`  prompt (review): ${promptPath}`);
    console.log(`Spawning reviewer (vendor=${args.vendor ?? "auto"})...`);
    const reviewed = runArticleAgent(platform, "review", prompt, args.vendor);
    if ("skip" in reviewed) {
      console.log(
        `[${tag} review] skipped: ${reviewed.reason}; using first-pass draft`,
      );
    } else {
      final = reviewed;
    }
  }

  const finalPath = writeDraft(outDir, label, platform.lang, final);
  console.log(`[${tag} final] ${final.title}`);
  console.log(`  md: ${finalPath}`);

  const posted = await platform.publish(final, args.force);
  const where = args.force ? "published" : platform.draftState;
  console.log(
    `${platform.name}: ${where} (${posted.url ?? `id=${posted.id}`})`,
  );
}

async function runSyncArticle(
  platform: ArticlePlatform,
  label: string,
  english: EnglishDraft,
  args: SnsArgs,
  outDir: string,
): Promise<void> {
  const prompt = buildTranslatePrompt(
    platform,
    readGuide(platform, "SOUL.md"),
    english,
  );
  const kind = `${platform.promptPrefix}translate`;
  const promptPath = writePrompt(outDir, `${label}-${kind}`, prompt);
  console.log(`  prompt (${kind.replace("-", " ")}): ${promptPath}`);

  if (args.dryRun) return;

  console.log(
    `Spawning ${platform.translator} (vendor=${args.vendor ?? "auto"})...`,
  );
  const draft = runArticleAgent(platform, "translate", prompt, args.vendor);
  if ("skip" in draft) {
    console.log(`[${platform.lang}/${platform.id}] skipped: ${draft.reason}`);
    return;
  }
  await finalizeArticle(platform, label, draft, english, args, outDir);
}

async function runAnnounceBluesky(
  label: string,
  english: EnglishDraft,
  url: string,
  args: SnsArgs,
  outDir: string,
): Promise<void> {
  const prompt = prepareAnnouncePrompt(english, url);
  const promptPath = writePrompt(outDir, `${label}-bluesky`, prompt);
  console.log(`  prompt (bluesky): ${promptPath}`);

  if (args.dryRun) return;

  console.log(
    `Spawning Bluesky announcer (vendor=${args.vendor ?? "auto"})...`,
  );
  const post = generateBlueskyAnnounce(english, url, args.vendor, prompt);
  if ("skip" in post) {
    console.log(`[bluesky] skipped: ${post.reason}`);
    return;
  }

  const draftPaths = writeBlueskyDraft(outDir, label, post);
  const preview =
    post.text.length > 60 ? `${post.text.slice(0, 60)}...` : post.text;
  console.log(`[bluesky] ${preview}`);
  console.log(`  txt: ${draftPaths.txtPath}`);

  if (!args.force) {
    console.log(
      "[bluesky] not posted: Bluesky has no draft mode; rerun with --force to post.",
    );
    return;
  }

  const posted = await publishToBluesky(post, announceLink(english, url));
  console.log(`Bluesky: posted (${posted.url ?? posted.uri})`);
}

async function runWeeklyDevto(
  args: SnsArgs,
  outDir: string,
  enPrompt: string,
): Promise<void> {
  const enPromptPath = writePrompt(outDir, "weekly-en", enPrompt);
  console.log(`[en/dev.to] prompt: ${enPromptPath}`);

  if (args.dryRun) return;

  console.log(`Spawning dev.to author (vendor=${args.vendor ?? "auto"})...`);
  const english = generateWeeklyEnglish(args.since, args.vendor, enPrompt);
  if ("skip" in english) {
    console.log(`[en/dev.to] skipped: ${english.reason}`);
    return;
  }

  const enPath = writeDraft(outDir, "weekly", "en", english);
  console.log(`[en/dev.to] ${english.title}`);
  console.log(`  md: ${enPath}`);

  const posted = await publishToDevto(english, args.force);
  const where = args.force ? "published" : "saved as draft";
  console.log(`dev.to: ${where} (${posted.url ?? `id=${posted.id}`})`);

  if (args.targets.has("bluesky") && posted.url) {
    await runAnnounceBluesky("weekly", english, posted.url, args, outDir);
  }
}

async function runWeeklyQiita(
  args: SnsArgs,
  outDir: string,
  gitBlock: string,
): Promise<void> {
  const prompt = buildWeeklyPrompt(readGuide(QIITA, "SOUL.md"), gitBlock);
  const promptPath = writePrompt(outDir, "weekly-ja", prompt);
  console.log(`[ja/qiita] prompt: ${promptPath}`);

  if (args.dryRun) return;

  console.log(`Spawning Qiita author (vendor=${args.vendor ?? "auto"})...`);
  const draft = runArticleAgent(QIITA, "author", prompt, args.vendor);
  if ("skip" in draft) {
    console.log(`[ja/qiita] skipped: ${draft.reason}`);
    return;
  }
  await finalizeArticle(QIITA, "weekly", draft, gitBlock, args, outDir);
}

async function runWeekly(args: SnsArgs, outDir: string): Promise<void> {
  console.log(`Collecting git context (since=${args.since})...`);
  const ctx = collectGitContext(args.since);
  if (ctx.commitCount === 0) {
    console.log("No commits in range. Aborting.");
    return;
  }
  const gitBlock = formatContextForPrompt(ctx);

  if (args.targets.has("devto")) {
    const enPrepared = prepareWeeklyEnglishPrompt(args.since);
    if ("skip" in enPrepared) {
      console.log(`[en/dev.to] skipped: ${enPrepared.reason}`);
    } else {
      await runWeeklyDevto(args, outDir, enPrepared.prompt);
    }
  }

  if (args.targets.has("qiita")) {
    await runWeeklyQiita(args, outDir, gitBlock);
  }

  if (args.dryRun) {
    console.log("[weekly] dry-run: prompts saved; skipping agents and upload");
  }
}

async function runSync(args: SnsArgs, outDir: string): Promise<void> {
  const summaries = args.articleId
    ? [{ id: args.articleId }]
    : (await fetchDevtoList(args.count)).map((s) => ({ id: s.id }));

  if (summaries.length === 0) {
    console.log("No dev.to articles found.");
    return;
  }

  for (const summary of summaries) {
    console.log(`\nFetching dev.to article id=${summary.id}...`);
    const article = await fetchDevtoArticle(summary.id);
    const english = articleToEnglishDraft(article);
    const enPath = writeDraft(outDir, String(summary.id), "en", english);
    console.log(`[en/dev.to source] ${english.title}`);
    console.log(`  md: ${enPath}`);
    for (const platform of [QIITA, TABNEWS]) {
      if (args.targets.has(platform.id))
        await runSyncArticle(
          platform,
          String(summary.id),
          english,
          args,
          outDir,
        );
    }
    if (args.targets.has("bluesky")) {
      await runAnnounceBluesky(
        String(summary.id),
        english,
        article.url,
        args,
        outDir,
      );
    }
  }
}

export async function runSns(argv: string[]): Promise<void> {
  const args = parseSnsArgs(argv);
  const outDir = ensureDraftDir(join(tmpdir(), `sns-drafts-${Date.now()}`));
  console.log(`Draft directory: ${outDir}`);
  console.log(
    `Mode: ${args.sync ? "sync (dev.to article → Qiita)" : `weekly (git since=${args.since})`}`,
  );
  console.log(`Targets: ${[...args.targets].join(", ")}`);
  console.log(`Upload: ${uploadMode(args)}`);

  if (args.sync) {
    await runSync(args, outDir);
  } else {
    await runWeekly(args, outDir);
  }

  if (args.dryRun) {
    console.log(`\nDry run complete. See prompts and drafts in:\n  ${outDir}`);
  }
}
