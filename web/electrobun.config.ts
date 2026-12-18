// electrobun.config.ts
export default {
	app: {
		name: "Battery Monitor",
		identifier: "com.example.battery-monitor",
		version: "0.1.0",
	},
	build: {
		bun: {
			entrypoint: "src/bun/index.ts",
		},
		views: {
			main: {
				entrypoint: "src/main.ts",
			},
		},
	},
};