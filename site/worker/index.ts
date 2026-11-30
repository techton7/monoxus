/**
 * Edge worker for monoxus.com.
 *
 * Runs only for paths listed in `wrangler.jsonc` `assets.run_worker_first`:
 * 1. Resolves canonical `/docs` redirects (`worker/redirects.ts`).
 * 2. Negotiates Markdown (`Accept: text/markdown` or `text/x-markdown`) on
 *    extensionless `/docs/*` routes by serving `<pathname>.md` from `ASSETS`.
 * 3. Falls through to `env.ASSETS.fetch(request)` for all other requests.
 */

import { resolveRedirect } from "./redirects.ts";

export interface Env {
	ASSETS: { fetch(request: Request): Promise<Response> };
}

const MARKDOWN_TYPES = ["text/markdown", "text/x-markdown"];

function withVaryAccept(response: Response): Response {
	const headers = new Headers(response.headers);
	const existingVary = headers.get("Vary");
	const hasAccept = existingVary
		?.split(",")
		.some((token) => token.trim().toLowerCase() === "accept");
	if (!hasAccept) {
		headers.append("Vary", "Accept");
	}
	return new Response(response.body, {
		status: response.status,
		statusText: response.statusText,
		headers,
	});
}

const worker = {
	async fetch(request: Request, env: Env): Promise<Response> {
		const url = new URL(request.url);

		const redirect = resolveRedirect(url);
		if (redirect) {
			return new Response(null, {
				status: redirect.status,
				headers: { Location: redirect.location },
			});
		}

		const isDocsPath = url.pathname.startsWith("/docs/");

		if ((request.method === "GET" || request.method === "HEAD") && isDocsPath) {
			const accept = request.headers.get("accept") ?? "";
			const trimmedPath = url.pathname.replace(/\/+$/, "");
			const lastSegment = trimmedPath.slice(trimmedPath.lastIndexOf("/") + 1);
			const wantsMarkdown = MARKDOWN_TYPES.some((type) => accept.includes(type));

			if (wantsMarkdown && lastSegment !== "" && !lastSegment.includes(".")) {
				const markdownUrl = new URL(url);
				markdownUrl.pathname = `${trimmedPath}.md`;
				const markdown = await env.ASSETS.fetch(new Request(markdownUrl, request));
				const contentType = markdown.headers.get("content-type")?.toLowerCase() ?? "";
				if (markdown.ok && !contentType.includes("text/html")) {
					const headers = new Headers(markdown.headers);
					headers.set("Content-Type", "text/markdown; charset=utf-8");
					return withVaryAccept(
						new Response(markdown.body, {
							status: markdown.status,
							statusText: markdown.statusText,
							headers,
						}),
					);
				}
			}
		}

		const response = await env.ASSETS.fetch(request);
		return isDocsPath ? withVaryAccept(response) : response;
	},
};

export default worker;
