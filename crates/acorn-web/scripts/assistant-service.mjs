// Starts `acorn serve assistant` for the browser smokes and the conformance suite.
//
// Uses the debug build (`cargo build --bin acorn`) unless ACORN_BINARY names another executable.
import { execFile, spawn } from 'node:child_process';
import { access, mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { fileURLToPath } from 'node:url';
import { promisify, stripVTControlCharacters } from 'node:util';

const repository = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const binary = resolve(process.env.ACORN_BINARY || join(repository, 'target/debug', process.platform === 'win32' ? 'acorn.exe' : 'acorn'));

/**
 * Renders a Desktop chat request with the real command, as `ask_with` in `acorn-host` runs it, without starting the agent.
 *
 * Resolves with the rendered prompt and rejects if `acorn` refuses the request.
 */
export const renderDesktopAsk = async ({ agent, context, message, turns }) => {
    await access(binary).catch(() => { throw new Error(`${binary} is missing. Run \`cargo build --bin acorn\` or set ACORN_BINARY.`); });
    const directory = await mkdtemp(join(tmpdir(), 'acorn-ask-'));
    const data = join(directory, 'context.json');
    const options = ['--format', 'json', '--output', 'json', '--timeout', '60s', '--backend', 'acp', '--agent', agent, '--no-tools', '--dry-run'];
    try {
        await writeFile(join(directory, '.acorn.json'), '{}');
        await writeFile(data, JSON.stringify({ target: null, findings: context, turns, omitted: false, message }));
        const { stdout } = await promisify(execFile)(binary, ['ask', 'run', 'oakley', data, ...options], { cwd: directory, windowsHide: true });
        return stdout;
    } finally {
        await rm(directory, { recursive: true, force: true });
    }
};
/**
 * Starts the service on a free loopback port and waits until it listens.
 *
 * `assistant` holds settings of the ACRE `assistant` section. The access bearer and any secrets in `env` reach the service as
 * environment variables, so they appear in neither the configuration file nor the command line.
 */
export const startAssistant = async ({ access: bearer, assistant, env = {} }) => {
    await access(binary).catch(() => { throw new Error(`${binary} is missing. Run \`cargo build --bin acorn\` or set ACORN_BINARY.`); });
    const directory = await mkdtemp(join(tmpdir(), 'acorn-assistant-'));
    const config = join(directory, 'acorn.json');
    const section = { bind: '127.0.0.1:0', access: { env: '${ACORN_ASSISTANT_ACCESS}' }, ...assistant };
    await writeFile(config, JSON.stringify({ assistant: section }));
    const { ACORN_LOG_LEVEL: _, ...inherited } = process.env;
    const service = spawn(binary, ['--no-local-database', 'serve', 'assistant', config], {
        cwd: directory,
        env: { ...inherited, ...env, ACORN_ASSISTANT_ACCESS: bearer },
        stdio: ['ignore', 'pipe', 'pipe'],
    });
    const logs = [];
    createInterface({ input: service.stderr }).on('line', line => { if (line) logs.push(stripVTControlCharacters(line)); });
    const exited = new Promise(done => service.once('close', done));
    const stop = async () => {
        service.kill();
        await exited;
        await rm(directory, { recursive: true, force: true });
    };
    const ready = new Promise((done, fail) => {
        let output = '';
        service.stdout.setEncoding('utf8').on('data', chunk => {
            output += chunk;
            if (output.includes('\n')) done(JSON.parse(output.slice(0, output.indexOf('\n'))));
        });
        service.once('error', fail);
        service.once('close', code => fail(new Error(`The assistant service exited with ${code}: ${logs.join('\n')}`)));
        setTimeout(() => fail(new Error('The assistant service did not report readiness within 10 seconds')), 10_000).unref();
    });
    return ready.then(({ address }) => ({ logs, origin: `http://${address}`, stop }), async error => { await stop(); throw error; });
};
