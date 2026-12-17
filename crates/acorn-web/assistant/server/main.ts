// Entry point: `node server/main.ts`. Configuration is described in ../README.md.
import { loadConfig } from "./config.ts";
import { createService } from "./service.ts";

const config = loadConfig(process.env);
const server = createService(config);
server.listen(config.port, config.host, () => {
  const address = server.address();
  const port = typeof address === "object" && address ? address.port : config.port;
  console.log(
    `acorn assistant listening on ${config.host}:${port} with ${config.provider} provider`,
  );
});
const stop = (): void => {
  server.close();
  server.closeAllConnections();
};
process.on("SIGINT", stop);
process.on("SIGTERM", stop);
