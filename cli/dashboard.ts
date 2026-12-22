import { randomBytes } from "node:crypto";
import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from "node:http";
import * as pc from "picocolors";
import { buildGraphData } from "./commands/recap/internal/graph.js";
import { collectRecap } from "./commands/recap/internal/index.js";
import { collectState } from "./commands/state/sessions.js";
import { buildTrajectory } from "./commands/state/trajectory/build.js";
import { RECAP_HTML } from "./dashboard/templates.js";
import { TRAJECTORY_HTML } from "./dashboard/trajectory-template.js";
import { isValidSid } from "./state/events.js";
import { resolveProjectRoot } from "./utils/fs-utils.js";
import {
  injectWindowToken,
  isLoopbackHost,
  isLoopbackOrigin,
  tokensMatch,
} from "./utils/loopback-http.js";

export const DASHBOARD_HOST = "127.0.0.1";
export const DEFAULT_DASHBOARD_PORT = 9847;
const DASHBOARD_AUTH_HEADER = "x-oma-dashboard-token";

export interface DashboardHandle {
  host: string;
  port: number;
  token: string;
  url: string;
  /**
   * Settles once the server is accepting connections. Rejects if binding
   * fails with anything but EADDRINUSE (which prints and exits); callers must
   * handle that rejection. `port` and `url` hold the bound port from then on,
   * which matters when `options.port` is 0.
   */
  ready: Promise<void>;
  close: () => Promise<void>;
}

export interface DashboardOptions {
  /** Page to open: `/recap` or `/trajectory?sid=…`. */
  route?: string;
  /** Project whose sessions the trajectory viewer lists. */
  projectDir?: string;
  /**
   * Port to bind instead of DASHBOARD_PORT. 0 asks the OS for a free port, so
   * callers that cannot own a fixed port (tests) never collide with another
   * listener; read the bound port from the handle after `ready`.
   */
  port?: number;
}

export function resolveDashboardPort(
  rawPort = process.env.DASHBOARD_PORT,
): number {
  if (!rawPort) return DEFAULT_DASHBOARD_PORT;

  const port = Number(rawPort);
  if (!Number.isInteger(port) || port < 1 || port > 65535) {
    throw new Error(
      `Invalid DASHBOARD_PORT: ${JSON.stringify(rawPort)}. Expected an integer from 1 to 65535.`,
    );
  }
  return port;
}

function isApiAuthorized(
  token: string,
  req: IncomingMessage,
  url: URL,
): boolean {
  const header = req.headers[DASHBOARD_AUTH_HEADER];
  const headerToken = Array.isArray(header) ? header[0] : header;
  return tokensMatch(token, headerToken ?? url.searchParams.get("token"));
}

function withDashboardToken(html: string, token: string): string {
  return injectWindowToken(html, "__OMA_DASHBOARD_TOKEN__", token);
}

function sendJson(res: ServerResponse, status: number, body: unknown): void {
  const text = JSON.stringify(body);
  res.writeHead(status, { "Content-Type": "application/json" });
  res.end(text);
}

function sendPage(res: ServerResponse, html: string, csp: string): void {
  res.writeHead(200, {
    "Content-Type": "text/html",
    "Content-Security-Policy": csp,
    "X-Content-Type-Options": "nosniff",
    "Referrer-Policy": "no-referrer",
  });
  res.end(html);
}

/**
 * Refuse requests that are not addressed to this loopback server (DNS
 * rebinding) or that come from a foreign page. Runs before any route so the
 * token-bearing HTML is never served to another origin.
 */
function rejectForeignRequest(
  req: IncomingMessage,
  port: number,
): { status: number; message: string } | null {
  if (!isLoopbackHost(req.headers.host, port)) {
    return { status: 421, message: "Misdirected request" };
  }
  if (!isLoopbackOrigin(req.headers.origin, port)) {
    return { status: 403, message: "Cross-origin request rejected" };
  }
  return null;
}

export function startDashboard(
  options: DashboardOptions = {},
): DashboardHandle {
  // Reassigned to the bound port on "listening", before any request arrives.
  let port = options.port ?? resolveDashboardPort();
  const route = options.route ?? "/recap";
  const token = randomBytes(32).toString("base64url");
  let url = `http://${DASHBOARD_HOST}:${port}${route}`;
  const projectDir = resolveProjectRoot(options.projectDir);

  const server = createServer(async (req, res) => {
    const rejection = rejectForeignRequest(req, port);
    if (rejection) {
      res.writeHead(rejection.status, { "Content-Type": "text/plain" });
      res.end(rejection.message);
      return;
    }

    // Host is validated above; build URLs from the bound address instead.
    const requestUrl = new URL(
      req.url || "/",
      `http://${DASHBOARD_HOST}:${port}`,
    );

    const { pathname, searchParams } = requestUrl;
    if (
      pathname.startsWith("/api/") &&
      !isApiAuthorized(token, req, requestUrl)
    ) {
      sendJson(res, 401, { error: "unauthorized" });
      return;
    }

    try {
      if (pathname === "/api/recap") {
        const topRaw = searchParams.get("top");
        const parsed = Number.parseInt(topRaw ?? "", 10);
        if (topRaw !== null && !Number.isFinite(parsed)) {
          sendJson(res, 400, { error: "top must be a finite integer" });
          return;
        }
        const top =
          topRaw === null ? undefined : Math.min(200, Math.max(1, parsed));
        const output = await collectRecap({
          window: searchParams.get("window") || "7d",
          tool: searchParams.get("tool") || undefined,
          top,
        });
        const graph = buildGraphData(output.entries, top);
        sendJson(res, 200, { ...output, graph });
      } else if (pathname === "/api/trajectory/sessions") {
        const state = collectState(projectDir);
        sendJson(res, 200, {
          active: state.index.active.main ?? null,
          sessions: state.sessions.map((session) => ({
            sid: session.sid,
            workflow: session.workflow,
            status: session.status,
            createdAt: session.createdAt,
          })),
        });
      } else if (pathname === "/api/trajectory") {
        const sid = searchParams.get("sid") ?? "";
        if (isValidSid(sid))
          sendJson(res, 200, buildTrajectory(sid, { projectDir }));
        else sendJson(res, 400, { error: "sid must be a valid session id" });
      } else if (pathname === "/trajectory") {
        sendPage(
          res,
          withDashboardToken(TRAJECTORY_HTML, token),
          "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; base-uri 'none'; form-action 'none'",
        );
      } else if (pathname === "/recap") {
        sendPage(
          res,
          withDashboardToken(RECAP_HTML, token),
          "default-src 'self'; script-src 'self' 'unsafe-inline' https://cdn.tailwindcss.com https://cdn.jsdelivr.net; connect-src 'self'; style-src 'self' 'unsafe-inline';",
        );
      } else sendJson(res, 404, { error: "not found" });
    } catch (err) {
      sendJson(res, 500, { error: String(err) });
    }
  });

  const onSigint = () => {
    console.log("\nShutting down...");
    void close().then(() => process.exit(0));
    setTimeout(() => process.exit(1), 3000).unref();
  };
  const onSigterm = () => process.emit("SIGINT");

  const release = (): void => {
    process.off("SIGINT", onSigint);
    process.off("SIGTERM", onSigterm);
  };

  const close = (): Promise<void> =>
    new Promise((resolve, reject) => {
      release();
      server.close((err) => (err ? reject(err) : resolve()));
    });

  process.once("SIGINT", onSigint);
  process.once("SIGTERM", onSigterm);

  const {
    promise: ready,
    resolve: markReady,
    reject: failReady,
  } = Promise.withResolvers<void>();
  let listening = false;

  server.on("error", (err: NodeJS.ErrnoException) => {
    // `ready` has already resolved; nothing can observe this error anymore.
    if (listening) throw err;
    failReady(err);
    if (err.code === "EADDRINUSE") {
      console.error(
        pc.red(
          `\n  Dashboard failed: port ${port} is already in use. Set DASHBOARD_PORT to another value.\n`,
        ),
      );
      process.exit(1);
    }
    // Any other bind failure (e.g. EACCES) is reported through `ready`, so the
    // caller prints its own message and sets the exit code. Rethrowing here
    // would crash with a stack trace before that handler runs. A caller that
    // ignores `ready` still sees the failure as an unhandled rejection.
    release();
  });

  const handle: DashboardHandle = {
    host: DASHBOARD_HOST,
    port,
    token,
    url,
    ready,
    close,
  };

  server.listen(port, DASHBOARD_HOST, () => {
    const address = server.address();
    if (address && typeof address === "object") port = address.port;
    url = `http://${DASHBOARD_HOST}:${port}${route}`;
    handle.port = port;
    handle.url = url;
    listening = true;
    markReady();
    console.log(pc.magenta(`\n  🛸 OMA Dashboard`));
    console.log(pc.white(`     ${url}\n`));
  });

  return handle;
}
