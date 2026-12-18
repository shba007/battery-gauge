// src/bun/index.ts
import { BrowserWindow } from "electrobun/bun";

const isDev = process.env.NODE_ENV !== "production";
const DEV_URL = "http://127.0.0.1:5173";

async function waitForServer(url: string, timeoutMs = 15000) {
	const start = Date.now();
	while (Date.now() - start < timeoutMs) {
		try {
			await fetch(url);
			return;
		} catch {
			await new Promise((resolve) => setTimeout(resolve, 200));
		}
	}
}

async function main() {
	if (isDev) {
		await waitForServer(DEV_URL);
	}

	new BrowserWindow({
		title: "Battery Monitor",
		url: isDev ? DEV_URL : "views://main/index.html",
		frame: {
			width: 900,
			height: 600,
			x: 200,
			y: 200,
		},
	});
}

main();