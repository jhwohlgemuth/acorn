# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_acorn_global_optspecs
	string join \n database-backend= P/database-path= N/no-local-database i/interactive X/offline w/watch watch-mode= p/poll-interval= t/threads= clear-cache clear-logs reset-database no-clear-cache cache-ttl= v/verbose q/quiet markdown-help show-completions= h/help V/version
end

function __fish_acorn_needs_command
	# Figure out if the current invocation already has a command.
	set -l cmd (commandline -opc)
	set -e cmd[1]
	argparse -s (__fish_acorn_global_optspecs) -- $cmd 2>/dev/null
	or return
	if set -q argv[1]
		# Also print the command, so this can be used to figure out what it is.
		echo $argv[1]
		return 1
	end
	return 0
end

function __fish_acorn_using_subcommand
	set -l cmd (__fish_acorn_needs_command)
	test -z "$cmd"
	and return 1
	contains -- $cmd[1] $argv
end

complete -c acorn -n "__fish_acorn_needs_command" -l database-backend -d 'Select database backend (`sqlite` or `duckdb`) for local cache/history storage' -r -f -a "sqlite\t'SQLite backend'
duckdb\t'DuckDB backend'"
complete -c acorn -n "__fish_acorn_needs_command" -s P -l database-path -d 'Override local database path (defaults to cache directory when omitted)' -r -F
complete -c acorn -n "__fish_acorn_needs_command" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_needs_command" -s p -l poll-interval -d 'Set the interval used by watch polling and Vale sync retries' -r
complete -c acorn -n "__fish_acorn_needs_command" -s t -l threads -d 'Limit concurrent work used for parallel processing' -r
complete -c acorn -n "__fish_acorn_needs_command" -l cache-ttl -d 'Override default cache TTL (in seconds). Default is 2592000 (30 days)' -r
complete -c acorn -n "__fish_acorn_needs_command" -l show-completions -d 'Write a shell completion script to standard output' -r -f -a "bash\t'Bash shell'
fish\t'Fish shell'
powershell\t'PowerShell'
zsh\t'Zsh shell'"
complete -c acorn -n "__fish_acorn_needs_command" -s N -l no-local-database -d 'Disable local database initialization at startup'
complete -c acorn -n "__fish_acorn_needs_command" -s i -l interactive -d 'Launch interactive terminal user interface (TUI)'
complete -c acorn -n "__fish_acorn_needs_command" -s X -l offline -d 'Prevent communication with the internet - intended for disconnected local environments'
complete -c acorn -n "__fish_acorn_needs_command" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_needs_command" -l clear-cache -d 'Clear database cache data and downloaded Chromium artifacts'
complete -c acorn -n "__fish_acorn_needs_command" -l clear-logs -d 'Clear ACORN-managed application audit logs'
complete -c acorn -n "__fish_acorn_needs_command" -l reset-database -d 'Clear all data from database (all tables)'
complete -c acorn -n "__fish_acorn_needs_command" -l no-clear-cache -d 'Disable automatic cache cleanup on startup (expires old cache entries)'
complete -c acorn -n "__fish_acorn_needs_command" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_needs_command" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_needs_command" -l markdown-help
complete -c acorn -n "__fish_acorn_needs_command" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_needs_command" -s V -l version -d 'Print version'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "check" -d 'Perform static analysis on research activity data and apply standardized best practices'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "lint" -d 'Perform static analysis on research activity data and apply standardized best practices'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "create" -d 'Create research resources like GitLab runners, MCP servers, etc.'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "daemon" -d 'Manage the ACORN daemon and its configured jobs locally or over SSH'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "doctor" -d 'Diagnose and correct system requirements for using acorn'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "diff" -d 'Compare files semantically or calculate pairwise similarity'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "download" -d 'Download research activity data from buckets or model weights for local inference'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "fetch" -d 'Download research activity data from buckets or model weights for local inference'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "pull" -d 'Download research activity data from buckets or model weights for local inference'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "export" -d 'Export research activity data to a specific target'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "infer" -d 'Run bounded inference through Needle or a configured prompt backend'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "ask" -d 'Run bounded inference through Needle or a configured prompt backend'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "format" -d 'Formats supported metadata standards in place (inherently includes some elements of `acorn check`)'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "fmt" -d 'Formats supported metadata standards in place (inherently includes some elements of `acorn check`)'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "gather" -d 'Gather persistent identifiers from documents, URLs, or text'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "harvest" -d 'Gather persistent identifiers from documents, URLs, or text'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "import" -d 'Import external metadata into ACORN'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "load" -d 'Import external metadata into ACORN'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "intake" -d 'Process Power Automate JSONL intake and reviewed project changes'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "link" -d 'Add linked data context to research activity data'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "mcp" -d 'Discover and invoke allowlisted tools on configured MCP servers'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "report" -d 'Generate bounded artifacts and publish immutable GitLab packages'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "say" -d 'Show Oakley saying the supplied text.'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "swhid" -d 'Calculate or verify a Software Hash Identifier (SWHID)'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "skill" -d 'Print the embedded ACORN skill path and copy agent instructions to clipboard'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "serve" -d 'Start a server (assistant, bot, MCP, etc.)'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "sync" -d 'Synchronize local inference configuration from ACORN model entries'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "tui" -d 'Launch the interactive terminal user interface (TUI)'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "exec" -d 'Execute constrained Rhai extensions'
complete -c acorn -n "__fish_acorn_needs_command" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand check" -s b -l branch -d 'Check files that were changed in a given Git branch' -r
complete -c acorn -n "__fish_acorn_using_subcommand check" -s c -l commit -d 'Check files that were changed in a given Git commit or commit range' -r
complete -c acorn -n "__fish_acorn_using_subcommand check" -l config -d 'Path to application configuration containing Rhai quality gates' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand check" -s p -l poll-interval -d 'Set the interval used by watch polling and analyzer sync retries' -r
complete -c acorn -n "__fish_acorn_using_subcommand check" -l filter -d 'Regular expression pattern(s) applied to absolute paths of files to include during checks' -r
complete -c acorn -n "__fish_acorn_using_subcommand check" -l format -d 'Force the file format used for standard input or clipboard text' -r
complete -c acorn -n "__fish_acorn_using_subcommand check" -l fuzzy -d 'Controlled-vocabulary fuzzy matching profile used by prose checks' -r -f -a "strict\t'Require high-confidence fuzzy matches'
off\t'Disable fuzzy scoring; exact, alias, identifier, and normalized matches remain enabled'
relaxed\t'Accept lower-confidence fuzzy matches while retaining ambiguity safeguards'"
complete -c acorn -n "__fish_acorn_using_subcommand check" -s i -l ignore -d 'Regular expression pattern(s) applied to absolute paths of files to exclude from checking' -r
complete -c acorn -n "__fish_acorn_using_subcommand check" -s S -l skip -d 'Skip one or more available check categories' -r
complete -c acorn -n "__fish_acorn_using_subcommand check" -s s -l standard -d 'Metadata standard to validate against' -r
complete -c acorn -n "__fish_acorn_using_subcommand check" -s r -l readability-test -d 'Readability test to use' -r
complete -c acorn -n "__fish_acorn_using_subcommand check" -l output -d 'Check and suggestion output format' -r -f -a "diff\t'Unified diff previews for proposed document changes'
human\t'Human-readable checks and fix summaries'
json\t'Machine-readable checks and fix proposals'
json-patch\t'RFC 6902 preview envelope for proposed document changes'
json-report\t'Machine-readable checks, fix proposals and versioned category execution states'
sarif\t'SARIF 2.1.0 diagnostic log for code-scanning and CI consumers'"
complete -c acorn -n "__fish_acorn_using_subcommand check" -l backend -d 'Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`' -r -f -a "acp\t'Run a local Agent Client Protocol process'
ollama\t'Call an Ollama server through its OpenAI-compatible HTTP API'
openai\t'Call an OpenAI-compatible HTTP endpoint'"
complete -c acorn -n "__fish_acorn_using_subcommand check" -l agent -d 'ACP agent identifier; defaults to `opencode`' -r -f -a "opencode\t'Run OpenCode\'s native ACP server'
claude\t'Run the Claude Agent ACP adapter with tools disabled'
codex\t'Run the Codex ACP adapter'
copilot\t'Run GitHub Copilot CLI\'s native ACP server'"
complete -c acorn -n "__fish_acorn_using_subcommand check" -l agent-executable -d 'Explicit ACP agent executable' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand check" -l working-directory -d 'ACP session working directory' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand check" -l model -d 'Model selector; required for OpenAI-compatible inference' -r
complete -c acorn -n "__fish_acorn_using_subcommand check" -l base-url -d 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`' -r
complete -c acorn -n "__fish_acorn_using_subcommand check" -l endpoint-mode -d 'OpenAI-compatible endpoint shape' -r -f -a "chat-completions\t'Use `POST /v1/chat/completions`'
responses\t'Use `POST /v1/responses`'"
complete -c acorn -n "__fish_acorn_using_subcommand check" -l timeout -d 'Maximum inference duration' -r
complete -c acorn -n "__fish_acorn_using_subcommand check" -l vale-directory -d 'Existing Vale installation directory containing the executable and `.vale.ini`' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand check" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand check" -l paste -d 'Check text copied to the system clipboard'
complete -c acorn -n "__fish_acorn_using_subcommand check" -s d -l disable-website-checks -d 'Disable website checks that require internet connection'
complete -c acorn -n "__fish_acorn_using_subcommand check" -l all -d 'Include all check results, including suggestions and info messages'
complete -c acorn -n "__fish_acorn_using_subcommand check" -s e -l exit-on-first-error -d 'Exit on first error'
complete -c acorn -n "__fish_acorn_using_subcommand check" -l ignore-sync-failure -d 'Continue watch mode when the prose analyzer cannot be synchronized'
complete -c acorn -n "__fish_acorn_using_subcommand check" -s m -l merge-request -d 'Format files that were changed in a given merge request (Gitlab) or pull request (GitHub)'
complete -c acorn -n "__fish_acorn_using_subcommand check" -l no-fail -d 'Prevent `acorn check` from exiting with a non-zero exit code when errors are found'
complete -c acorn -n "__fish_acorn_using_subcommand check" -l raw -d 'Suppress output from external commands (e.g., Vale) while preserving ACORN output — useful for piping'
complete -c acorn -n "__fish_acorn_using_subcommand check" -l skip-verify-checksum -d 'Skip checksum verification when downloading files (e.g., downloading Vale to perform static analysis of prose) > CAUTION: Use at your own risk'
complete -c acorn -n "__fish_acorn_using_subcommand check" -s t -l terse -d 'Use compact output format instead of detailed output'
complete -c acorn -n "__fish_acorn_using_subcommand check" -l suggest-fixes -d 'Ask the configured inference backend for bounded, non-executable fix proposals'
complete -c acorn -n "__fish_acorn_using_subcommand check" -l no-tools -d 'Run the ACP agent without its own tools, in an empty temporary folder'
complete -c acorn -n "__fish_acorn_using_subcommand check" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand check" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand check" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand check" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s b -l branch -d 'Check files that were changed in a given Git branch' -r
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s c -l commit -d 'Check files that were changed in a given Git commit or commit range' -r
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l config -d 'Path to application configuration containing Rhai quality gates' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s p -l poll-interval -d 'Set the interval used by watch polling and analyzer sync retries' -r
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l filter -d 'Regular expression pattern(s) applied to absolute paths of files to include during checks' -r
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l format -d 'Force the file format used for standard input or clipboard text' -r
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l fuzzy -d 'Controlled-vocabulary fuzzy matching profile used by prose checks' -r -f -a "strict\t'Require high-confidence fuzzy matches'
off\t'Disable fuzzy scoring; exact, alias, identifier, and normalized matches remain enabled'
relaxed\t'Accept lower-confidence fuzzy matches while retaining ambiguity safeguards'"
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s i -l ignore -d 'Regular expression pattern(s) applied to absolute paths of files to exclude from checking' -r
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s S -l skip -d 'Skip one or more available check categories' -r
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s s -l standard -d 'Metadata standard to validate against' -r
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s r -l readability-test -d 'Readability test to use' -r
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l output -d 'Check and suggestion output format' -r -f -a "diff\t'Unified diff previews for proposed document changes'
human\t'Human-readable checks and fix summaries'
json\t'Machine-readable checks and fix proposals'
json-patch\t'RFC 6902 preview envelope for proposed document changes'
json-report\t'Machine-readable checks, fix proposals and versioned category execution states'
sarif\t'SARIF 2.1.0 diagnostic log for code-scanning and CI consumers'"
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l backend -d 'Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`' -r -f -a "acp\t'Run a local Agent Client Protocol process'
ollama\t'Call an Ollama server through its OpenAI-compatible HTTP API'
openai\t'Call an OpenAI-compatible HTTP endpoint'"
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l agent -d 'ACP agent identifier; defaults to `opencode`' -r -f -a "opencode\t'Run OpenCode\'s native ACP server'
claude\t'Run the Claude Agent ACP adapter with tools disabled'
codex\t'Run the Codex ACP adapter'
copilot\t'Run GitHub Copilot CLI\'s native ACP server'"
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l agent-executable -d 'Explicit ACP agent executable' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l working-directory -d 'ACP session working directory' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l model -d 'Model selector; required for OpenAI-compatible inference' -r
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l base-url -d 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`' -r
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l endpoint-mode -d 'OpenAI-compatible endpoint shape' -r -f -a "chat-completions\t'Use `POST /v1/chat/completions`'
responses\t'Use `POST /v1/responses`'"
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l timeout -d 'Maximum inference duration' -r
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l vale-directory -d 'Existing Vale installation directory containing the executable and `.vale.ini`' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l paste -d 'Check text copied to the system clipboard'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s d -l disable-website-checks -d 'Disable website checks that require internet connection'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l all -d 'Include all check results, including suggestions and info messages'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s e -l exit-on-first-error -d 'Exit on first error'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l ignore-sync-failure -d 'Continue watch mode when the prose analyzer cannot be synchronized'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s m -l merge-request -d 'Format files that were changed in a given merge request (Gitlab) or pull request (GitHub)'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l no-fail -d 'Prevent `acorn check` from exiting with a non-zero exit code when errors are found'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l raw -d 'Suppress output from external commands (e.g., Vale) while preserving ACORN output — useful for piping'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l skip-verify-checksum -d 'Skip checksum verification when downloading files (e.g., downloading Vale to perform static analysis of prose) > CAUTION: Use at your own risk'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s t -l terse -d 'Use compact output format instead of detailed output'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l suggest-fixes -d 'Ask the configured inference backend for bounded, non-executable fix proposals'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -l no-tools -d 'Run the ACP agent without its own tools, in an empty temporary folder'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand lint" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand create; and not __fish_seen_subcommand_from mcp runner bot secret help" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand create; and not __fish_seen_subcommand_from mcp runner bot secret help" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand create; and not __fish_seen_subcommand_from mcp runner bot secret help" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand create; and not __fish_seen_subcommand_from mcp runner bot secret help" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand create; and not __fish_seen_subcommand_from mcp runner bot secret help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand create; and not __fish_seen_subcommand_from mcp runner bot secret help" -f -a "mcp" -d 'Model context provider (MCP) server'
complete -c acorn -n "__fish_acorn_using_subcommand create; and not __fish_seen_subcommand_from mcp runner bot secret help" -f -a "runner" -d 'GitLab runner'
complete -c acorn -n "__fish_acorn_using_subcommand create; and not __fish_seen_subcommand_from mcp runner bot secret help" -f -a "bot" -d 'Bot server container'
complete -c acorn -n "__fish_acorn_using_subcommand create; and not __fish_seen_subcommand_from mcp runner bot secret help" -f -a "secret" -d 'Cryptographically secure 256-bit secret'
complete -c acorn -n "__fish_acorn_using_subcommand create; and not __fish_seen_subcommand_from mcp runner bot secret help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from mcp" -l output -d 'MCPB destination' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from mcp" -l binary -d 'Executable to package; defaults to the running ACORN executable' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from mcp" -l platform -d 'Target platform; required when packaging another executable' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from mcp" -l kitfile -d 'Authoring Kitfile to update after creating the bundle' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from mcp" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from mcp" -l clobber -d 'Replace an existing regular bundle'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from mcp" -l dry-run -l what-if -d 'Validate and print the plan without writing files'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from mcp" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from mcp" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from mcp" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from mcp" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -s c -l config -d 'Path to configuration file for creating the resource' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -l description -d 'Runner description (alternative to providing a configuration file)' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -s g -l group -d 'GitLab group ID to create a runner for (alternative to providing a configuration file)' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -s r -l repo -d 'GitLab repository domain override for runner creation (e.g., code.ornl.gov)' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -s p -l project -d 'GitLab project ID to create a runner for (alternative to providing a configuration file)' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -s n -l name -d 'Runner container name for container executors; shell runners use --description' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -s s -l server -d 'Hosting server location (for use during registration)' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -s t -l tags -d 'Tags to register the runner with (alternative to providing a configuration file)' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -s R -l runtime -d 'Runner runtime override (docker, podman, apptainer, shell, and others). Defaults to the configured executor or Docker' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -l host -d 'SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias)' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -l context -d 'Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -l no-config -d 'Use only command-line arguments without discovering an application configuration'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -s u -l untagged -d 'Whether this runner can pick up jobs without matching tags (alternative to providing a configuration file)'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from runner" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -s b -l bind -d 'Address and port for the bot HTTP server to bind to' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -s p -l port -d 'Port for the bot HTTP server to bind to' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -l after -d 'Initial ISO 8601 timestamp to start polling from' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -l poll-interval -d 'Polling interval in seconds' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -s R -l runtime -d 'Container runtime (docker, podman, apptainer)' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -l event-source -d 'Event delivery source' -r -f -a "poll\t'Poll GitLab\'s Events API'
webhook\t'Receive authenticated GitLab webhooks'
hybrid\t'Receive webhooks and retain polling as best-effort reconciliation'"
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -l public-url -d 'Externally reachable HTTPS base URL for webhook delivery' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -l config -d 'Application configuration containing deployment-owned workflow policy' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -s n -l name -d 'Container name (defaults to `acorn-bot-{identifier}`)' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -s i -l image -d 'Acorn Docker image to use for the bot container' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -s D -l domain -d 'GitLab domain override (e.g., code.ornl.gov)' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -l volume -d 'Persistent named volume for bot state' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -l config-volume -d 'Existing configuration volume containing .acorn, mounted read-only instead of the local config path' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -l host -d 'SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias)' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -l context -d 'Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)' -r
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -l register-webhook -d 'Register the project webhook before starting'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -s d -l detach -d 'Run as detached container/service instead of foreground/in-process'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from bot" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from secret" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from secret" -l paste -l clipboard -d 'Copy the generated value to the system clipboard'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from secret" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from secret" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from secret" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from secret" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from help" -f -a "mcp" -d 'Model context provider (MCP) server'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from help" -f -a "runner" -d 'GitLab runner'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from help" -f -a "bot" -d 'Bot server container'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from help" -f -a "secret" -d 'Cryptographically secure 256-bit secret'
complete -c acorn -n "__fish_acorn_using_subcommand create; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -l host -d 'SSH host or alias for remote daemon management' -r
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "verify-bundle" -d 'Verify a signed paired release archive without installing it'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "install" -d 'Install or update the daemon service with a configuration file'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "uninstall" -d 'Remove the registered user service'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "start" -d 'Start the registered user service'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "stop" -d 'Stop the registered user service'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "restart" -d 'Restart the registered user service'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "service-status" -d 'Show the user service manager\'s status, and the assistant service\'s state when acornd runs one'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "list" -d 'List configured daemon jobs'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "status" -d 'Show a job and its latest run'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "history" -d 'Show a job\'s recent runs'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "run" -d 'Queue a job immediately'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "pause" -d 'Pause a configured job'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "resume" -d 'Resume a configured job'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "reload" -d 'Reload configured jobs atomically'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and not __fish_seen_subcommand_from verify-bundle install uninstall start stop restart service-status list status history run pause resume reload help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from verify-bundle" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from verify-bundle" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from verify-bundle" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from verify-bundle" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from verify-bundle" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from install" -l config -d 'ACRE configuration path' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from install" -l bundle -d 'Signed paired acorn/acornd release archive to stage and activate' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from install" -l release-url -d 'Public package registry base URL for a remote signed bundle' -r
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from install" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from install" -l linger -d 'Ask logind to keep this user\'s service manager after logout'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from install" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from install" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from install" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from install" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from uninstall" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from uninstall" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from uninstall" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from uninstall" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from uninstall" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from start" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from start" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from start" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from start" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from start" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from stop" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from stop" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from stop" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from stop" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from stop" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from restart" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from restart" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from restart" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from restart" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from restart" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from service-status" -l config -d 'ACRE configuration path used to locate the local listener' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from service-status" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from service-status" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from service-status" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from service-status" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from service-status" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from list" -l config -d 'ACRE configuration path used to locate the local listener' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from list" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from list" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from list" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from list" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from list" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from status" -l config -d 'ACRE configuration path used to locate the local listener' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from status" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from status" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from status" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from status" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from status" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from history" -l limit -d 'Maximum number of runs, up to 100' -r
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from history" -l config -d 'ACRE configuration path used to locate the local listener' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from history" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from history" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from history" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from history" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from history" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from run" -l config -d 'ACRE configuration path used to locate the local listener' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from run" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from run" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from run" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from run" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from run" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from pause" -l config -d 'ACRE configuration path used to locate the local listener' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from pause" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from pause" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from pause" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from pause" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from pause" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from resume" -l config -d 'ACRE configuration path used to locate the local listener' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from resume" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from resume" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from resume" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from resume" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from resume" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from reload" -l config -d 'ACRE configuration path used to locate the local listener' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from reload" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from reload" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from reload" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from reload" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from reload" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "verify-bundle" -d 'Verify a signed paired release archive without installing it'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "install" -d 'Install or update the daemon service with a configuration file'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "uninstall" -d 'Remove the registered user service'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "start" -d 'Start the registered user service'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "stop" -d 'Stop the registered user service'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "restart" -d 'Restart the registered user service'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "service-status" -d 'Show the user service manager\'s status, and the assistant service\'s state when acornd runs one'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "list" -d 'List configured daemon jobs'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "status" -d 'Show a job and its latest run'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "history" -d 'Show a job\'s recent runs'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "run" -d 'Queue a job immediately'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "pause" -d 'Pause a configured job'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "resume" -d 'Resume a configured job'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "reload" -d 'Reload configured jobs atomically'
complete -c acorn -n "__fish_acorn_using_subcommand daemon; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand doctor" -l fix-id -d 'Apply one current registered host repair matching the separately reviewed digest' -r
complete -c acorn -n "__fish_acorn_using_subcommand doctor" -l reviewed-digest -d 'SHA-256 from the matching --preview-fixes result; changed host plans are refused' -r
complete -c acorn -n "__fish_acorn_using_subcommand doctor" -s c -l check -d 'Select one or more available diagnostic checks' -r -f -a "all\t''
system\t''
memory\t''
network\t''
gpu\t''
software\t''"
complete -c acorn -n "__fish_acorn_using_subcommand doctor" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand doctor" -l preview-fixes -d 'Preview registered host repair commands and their review digests without applying changes'
complete -c acorn -n "__fish_acorn_using_subcommand doctor" -s f -l fix -d 'Auto-correct systems issues where possible'
complete -c acorn -n "__fish_acorn_using_subcommand doctor" -s i -l interactive -d 'Start interactive TUI to selectively apply fixes'
complete -c acorn -n "__fish_acorn_using_subcommand doctor" -s r -l report -d 'Choose to output a JSON issue report to stdout'
complete -c acorn -n "__fish_acorn_using_subcommand doctor" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand doctor" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand doctor" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand doctor" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand diff" -l cutoff -d 'Positive numeric difference cutoff' -r
complete -c acorn -n "__fish_acorn_using_subcommand diff" -l format -d 'Comparison output format' -r -f -a "diff\t'Unified semantic diff'
json\t'Structured similarity result'
json-patch\t'RFC 6902 JSON Patch'
text\t'Human-readable similarity result'"
complete -c acorn -n "__fish_acorn_using_subcommand diff" -l length -d 'Positive prefix or suffix scalar count' -r
complete -c acorn -n "__fish_acorn_using_subcommand diff" -l max-collection-items -d 'Maximum generated or supplied collection items' -r
complete -c acorn -n "__fish_acorn_using_subcommand diff" -l max-input-scalars -d 'Maximum Unicode scalar values in either textual operand' -r
complete -c acorn -n "__fish_acorn_using_subcommand diff" -l max-work-units -d 'Maximum charged comparison work units' -r
complete -c acorn -n "__fish_acorn_using_subcommand diff" -l method -d 'Pairwise similarity method; switches from semantic diff mode' -r -f -a "absolute-difference\t'Piecewise-linear similarity over absolute numeric difference'
cologne-phonetic\t'German-language Cologne phonetic encoding equality'
cosine\t'Cosine similarity over comma- or whitespace-delimited finite vectors'
damerau-levenshtein\t'Unrestricted unit-cost Damerau-Levenshtein similarity'
exact\t'Exact textual equality'
extended-jaccard\t'Thresholded fuzzy Jaccard over unique token matches'
hamming\t'Equal-length scalar Hamming similarity'
jaccard\t'Deduplicated Jaccard set similarity'
jaro\t'Conventional Jaro similarity'
jaro-winkler\t'Conventional Jaro-Winkler similarity'
levenshtein\t'Unit-cost Levenshtein similarity'
metaphone\t'English-language original Metaphone encoding equality'
monge-elkan\t'Directional Monge-Elkan token similarity'
optimal-string-alignment\t'Restricted optimal string alignment similarity'
overlap\t'Deduplicated overlap coefficient'
percentage-difference\t'Piecewise-linear similarity over symmetric percentage difference'
prefix\t'Exact equality over a leading scalar count'
soft-tfidf\t'Soft TF-IDF over an explicit two-document corpus'
sorensen-dice\t'Deduplicated Sorensen-Dice set similarity'
soundex\t'English-language American Soundex encoding equality'
suffix\t'Exact equality over a trailing scalar count'
tfidf-cosine\t'TF-IDF cosine over an explicit two-document corpus'
weighted-levenshtein\t'Weighted Levenshtein with the documented default edit costs'"
complete -c acorn -n "__fish_acorn_using_subcommand diff" -l ngram-width -d 'Use unpadded character n-grams instead of words for set methods' -r
complete -c acorn -n "__fish_acorn_using_subcommand diff" -l preprocess -d 'Text preprocessing; defaults to raw' -r -f -a "case-fold\t'Apply full, locale-independent Unicode case folding'
lowercase\t'Apply Rust Unicode lowercase mapping'
nfc\t'Apply Unicode canonical normalization form C'
nfkc\t'Apply Unicode compatibility normalization form KC'
raw\t'Preserve the original scalar sequence'"
complete -c acorn -n "__fish_acorn_using_subcommand diff" -s s -l standard -d 'Metadata standard override' -r
complete -c acorn -n "__fish_acorn_using_subcommand diff" -l threshold -d 'Token-match threshold from zero to one' -r
complete -c acorn -n "__fish_acorn_using_subcommand diff" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand diff" -l values -d 'Treat both operands as literal values instead of file paths'
complete -c acorn -n "__fish_acorn_using_subcommand diff" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand diff" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand diff" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand diff" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s c -l config -d 'Path to configuration file (JSON, JSONC, or YAML)' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l filter -d 'Regular expression pattern(s) used to include files while downloading' -r
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s i -l ignore -d 'Regular expression pattern(s) to ignore while downloading' -r
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s o -l output -d 'Path to output directory where the downloaded content should be saved' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l archive-format -d 'Force archive handling and bypass content inference' -r -f -a "7z\t'7-Zip archive'
tar\t'Uncompressed TAR archive'
tar.gz\t'Gzip-compressed TAR archive'
zip\t'ZIP archive'"
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l netrc-file -d 'Use exactly this netrc file for HTTPS BagIt archive downloads' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s f -l flatten -d 'Save downloaded files directly beneath the output directory'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s C -l clobber -d 'Replace existing files or directories at selected output paths'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l netrc -d 'Use the netrc file in your home directory for HTTPS BagIt archive downloads'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l strict -d 'Reject deprecated research activity fields during database ingestion'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l canonicalize -d 'Rewrite deprecated research activity fields before database ingestion'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "chromium" -d 'Install the pinned Chromium build used by PDF export'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "model" -d 'Download model weights for use with ACORN research harnesses and local inference'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "needle" -d 'Download and verify the pinned Needle 3 engine, model, and license for this platform'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "reviewed" -d 'Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "vale" -d 'Install the pinned Vale build used by prose analysis'
complete -c acorn -n "__fish_acorn_using_subcommand download; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from chromium" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from chromium" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from chromium" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from chromium" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from chromium" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l model-file -d 'URI or local path to a model list file' -r
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -s c -l config -d 'Path to an application configuration file listing models' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l search-limit -d 'Maximum number of Hugging Face repositories to search' -r
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l minimum-popularity -d 'Minimum downloads required for a GGUF fallback repository' -r
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l sync -d 'Synchronize resolved models with configured inference applications' -r -f -a "all\t'Synchronize all eligible targets'
opencode\t'Synchronize OpenCode only'
llama-swap\t'Synchronize llama-swap only'
vscode\t'Synchronize VS Code only'
goose\t'Synchronize Goose CLI only'"
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l filter -d 'Regular expression pattern(s) used to include model weight sources while downloading' -r
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -s i -l ignore -d 'Regular expression pattern(s) to ignore model weight sources while downloading' -r
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l quantization -d 'Ordered, exact GGUF quantizations to consider' -r
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l gpu-memory -d 'Maximum GPU memory available for model weights' -r
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -s o -l local-dir -l output -d 'Local directory where downloaded model weights should be saved' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l whitelist -d 'Only download models with these user-facing names' -r
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l whitelist-file -d 'URI or local path to a model whitelist file' -r
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l format -d 'Output format for --raw results' -r -f -a "json\t''
yaml\t''"
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l no-fallback -d 'Disable automatic GGUF fallback repository discovery'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l interactive -d 'Open an interactive picker when fallback finds multiple repositories'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l force -d 'Assume synchronized models exist under the models directory'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l dry-run -l what-if -d 'Preview resolution and synchronization without writes'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l copy -d 'Copy local model files into the model directory instead of referencing in place'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l symlink -d 'Create symlinks to local model files in the model directory instead of referencing in place'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l skip-verify-checksum -d 'Skip SHA-256 checksum verification when checksum sidecar metadata is available'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -l raw -d 'Output structured JSON (or YAML with --format yaml) of resolved models'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from model" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from needle" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from needle" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from needle" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from needle" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from needle" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from reviewed" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from reviewed" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from reviewed" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from reviewed" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from reviewed" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from reviewed" -f -a "apply" -d 'Download an exact review into a new directory; emit verified file receipts'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from reviewed" -f -a "plan" -d 'Read immutable file metadata and emit a review; no payload files are downloaded'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from reviewed" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from vale" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from vale" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from vale" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from vale" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from vale" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from help" -f -a "chromium" -d 'Install the pinned Chromium build used by PDF export'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from help" -f -a "model" -d 'Download model weights for use with ACORN research harnesses and local inference'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from help" -f -a "needle" -d 'Download and verify the pinned Needle 3 engine, model, and license for this platform'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from help" -f -a "reviewed" -d 'Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from help" -f -a "vale" -d 'Install the pinned Vale build used by prose analysis'
complete -c acorn -n "__fish_acorn_using_subcommand download; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s c -l config -d 'Path to configuration file (JSON, JSONC, or YAML)' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l filter -d 'Regular expression pattern(s) used to include files while downloading' -r
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s i -l ignore -d 'Regular expression pattern(s) to ignore while downloading' -r
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s o -l output -d 'Path to output directory where the downloaded content should be saved' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l archive-format -d 'Force archive handling and bypass content inference' -r -f -a "7z\t'7-Zip archive'
tar\t'Uncompressed TAR archive'
tar.gz\t'Gzip-compressed TAR archive'
zip\t'ZIP archive'"
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l netrc-file -d 'Use exactly this netrc file for HTTPS BagIt archive downloads' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s f -l flatten -d 'Save downloaded files directly beneath the output directory'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s C -l clobber -d 'Replace existing files or directories at selected output paths'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l netrc -d 'Use the netrc file in your home directory for HTTPS BagIt archive downloads'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l strict -d 'Reject deprecated research activity fields during database ingestion'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l canonicalize -d 'Rewrite deprecated research activity fields before database ingestion'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "chromium" -d 'Install the pinned Chromium build used by PDF export'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "model" -d 'Download model weights for use with ACORN research harnesses and local inference'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "needle" -d 'Download and verify the pinned Needle 3 engine, model, and license for this platform'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "reviewed" -d 'Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "vale" -d 'Install the pinned Vale build used by prose analysis'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from chromium" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from chromium" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from chromium" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from chromium" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from chromium" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l model-file -d 'URI or local path to a model list file' -r
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -s c -l config -d 'Path to an application configuration file listing models' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l search-limit -d 'Maximum number of Hugging Face repositories to search' -r
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l minimum-popularity -d 'Minimum downloads required for a GGUF fallback repository' -r
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l sync -d 'Synchronize resolved models with configured inference applications' -r -f -a "all\t'Synchronize all eligible targets'
opencode\t'Synchronize OpenCode only'
llama-swap\t'Synchronize llama-swap only'
vscode\t'Synchronize VS Code only'
goose\t'Synchronize Goose CLI only'"
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l filter -d 'Regular expression pattern(s) used to include model weight sources while downloading' -r
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -s i -l ignore -d 'Regular expression pattern(s) to ignore model weight sources while downloading' -r
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l quantization -d 'Ordered, exact GGUF quantizations to consider' -r
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l gpu-memory -d 'Maximum GPU memory available for model weights' -r
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -s o -l local-dir -l output -d 'Local directory where downloaded model weights should be saved' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l whitelist -d 'Only download models with these user-facing names' -r
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l whitelist-file -d 'URI or local path to a model whitelist file' -r
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l format -d 'Output format for --raw results' -r -f -a "json\t''
yaml\t''"
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l no-fallback -d 'Disable automatic GGUF fallback repository discovery'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l interactive -d 'Open an interactive picker when fallback finds multiple repositories'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l force -d 'Assume synchronized models exist under the models directory'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l dry-run -l what-if -d 'Preview resolution and synchronization without writes'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l copy -d 'Copy local model files into the model directory instead of referencing in place'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l symlink -d 'Create symlinks to local model files in the model directory instead of referencing in place'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l skip-verify-checksum -d 'Skip SHA-256 checksum verification when checksum sidecar metadata is available'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -l raw -d 'Output structured JSON (or YAML with --format yaml) of resolved models'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from model" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from needle" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from needle" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from needle" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from needle" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from needle" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from reviewed" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from reviewed" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from reviewed" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from reviewed" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from reviewed" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from reviewed" -f -a "apply" -d 'Download an exact review into a new directory; emit verified file receipts'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from reviewed" -f -a "plan" -d 'Read immutable file metadata and emit a review; no payload files are downloaded'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from reviewed" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from vale" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from vale" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from vale" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from vale" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from vale" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from help" -f -a "chromium" -d 'Install the pinned Chromium build used by PDF export'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from help" -f -a "model" -d 'Download model weights for use with ACORN research harnesses and local inference'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from help" -f -a "needle" -d 'Download and verify the pinned Needle 3 engine, model, and license for this platform'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from help" -f -a "reviewed" -d 'Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from help" -f -a "vale" -d 'Install the pinned Vale build used by prose analysis'
complete -c acorn -n "__fish_acorn_using_subcommand fetch; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s c -l config -d 'Path to configuration file (JSON, JSONC, or YAML)' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l filter -d 'Regular expression pattern(s) used to include files while downloading' -r
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s i -l ignore -d 'Regular expression pattern(s) to ignore while downloading' -r
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s o -l output -d 'Path to output directory where the downloaded content should be saved' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l archive-format -d 'Force archive handling and bypass content inference' -r -f -a "7z\t'7-Zip archive'
tar\t'Uncompressed TAR archive'
tar.gz\t'Gzip-compressed TAR archive'
zip\t'ZIP archive'"
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l netrc-file -d 'Use exactly this netrc file for HTTPS BagIt archive downloads' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s f -l flatten -d 'Save downloaded files directly beneath the output directory'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s C -l clobber -d 'Replace existing files or directories at selected output paths'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l netrc -d 'Use the netrc file in your home directory for HTTPS BagIt archive downloads'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l strict -d 'Reject deprecated research activity fields during database ingestion'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -l canonicalize -d 'Rewrite deprecated research activity fields before database ingestion'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "chromium" -d 'Install the pinned Chromium build used by PDF export'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "model" -d 'Download model weights for use with ACORN research harnesses and local inference'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "needle" -d 'Download and verify the pinned Needle 3 engine, model, and license for this platform'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "reviewed" -d 'Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "vale" -d 'Install the pinned Vale build used by prose analysis'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and not __fish_seen_subcommand_from chromium model needle reviewed vale help" -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from chromium" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from chromium" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from chromium" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from chromium" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from chromium" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l model-file -d 'URI or local path to a model list file' -r
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -s c -l config -d 'Path to an application configuration file listing models' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l search-limit -d 'Maximum number of Hugging Face repositories to search' -r
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l minimum-popularity -d 'Minimum downloads required for a GGUF fallback repository' -r
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l sync -d 'Synchronize resolved models with configured inference applications' -r -f -a "all\t'Synchronize all eligible targets'
opencode\t'Synchronize OpenCode only'
llama-swap\t'Synchronize llama-swap only'
vscode\t'Synchronize VS Code only'
goose\t'Synchronize Goose CLI only'"
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l filter -d 'Regular expression pattern(s) used to include model weight sources while downloading' -r
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -s i -l ignore -d 'Regular expression pattern(s) to ignore model weight sources while downloading' -r
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l quantization -d 'Ordered, exact GGUF quantizations to consider' -r
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l gpu-memory -d 'Maximum GPU memory available for model weights' -r
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -s o -l local-dir -l output -d 'Local directory where downloaded model weights should be saved' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l whitelist -d 'Only download models with these user-facing names' -r
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l whitelist-file -d 'URI or local path to a model whitelist file' -r
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l format -d 'Output format for --raw results' -r -f -a "json\t''
yaml\t''"
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l no-fallback -d 'Disable automatic GGUF fallback repository discovery'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l interactive -d 'Open an interactive picker when fallback finds multiple repositories'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l force -d 'Assume synchronized models exist under the models directory'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l dry-run -l what-if -d 'Preview resolution and synchronization without writes'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l copy -d 'Copy local model files into the model directory instead of referencing in place'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l symlink -d 'Create symlinks to local model files in the model directory instead of referencing in place'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l skip-verify-checksum -d 'Skip SHA-256 checksum verification when checksum sidecar metadata is available'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -l raw -d 'Output structured JSON (or YAML with --format yaml) of resolved models'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from model" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from needle" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from needle" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from needle" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from needle" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from needle" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from reviewed" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from reviewed" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from reviewed" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from reviewed" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from reviewed" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from reviewed" -f -a "apply" -d 'Download an exact review into a new directory; emit verified file receipts'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from reviewed" -f -a "plan" -d 'Read immutable file metadata and emit a review; no payload files are downloaded'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from reviewed" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from vale" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from vale" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from vale" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from vale" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from vale" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from help" -f -a "chromium" -d 'Install the pinned Chromium build used by PDF export'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from help" -f -a "model" -d 'Download model weights for use with ACORN research harnesses and local inference'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from help" -f -a "needle" -d 'Download and verify the pinned Needle 3 engine, model, and license for this platform'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from help" -f -a "reviewed" -d 'Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from help" -f -a "vale" -d 'Install the pinned Vale build used by prose analysis'
complete -c acorn -n "__fish_acorn_using_subcommand pull; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand export" -s b -l branch -d 'Export files that were changed in a given Git branch' -r
complete -c acorn -n "__fish_acorn_using_subcommand export" -l chrome-path -d 'Chrome or Chromium executable to use for PDF export and for the diagrams in RevealJS presentations' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand export" -s c -l commit -d 'Export files that were changed in a given Git commit' -r
complete -c acorn -n "__fish_acorn_using_subcommand export" -l config -d 'Path to application configuration containing crosswalk import defaults' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand export" -s f -l format -d 'Export target file format' -r -f -a "pdf\t''
bag\t''
cff\t''
docx\t''
json\t''
json-ld\t''
jsonl\t''
markdown\t''
powerpoint\t''
rdf-xml\t''
revealjs\t''
turtle\t''
yaml\t''
zon\t''"
complete -c acorn -n "__fish_acorn_using_subcommand export" -l archive-format -d 'BagIt archive container format' -r -f -a "7z\t'7-Zip archive'
tar\t'Uncompressed TAR archive'
tar.gz\t'Gzip-compressed TAR archive'
zip\t'ZIP archive'"
complete -c acorn -n "__fish_acorn_using_subcommand export" -l filter -d 'Regular expression pattern(s) applied to absolute paths of files to include during export' -r
complete -c acorn -n "__fish_acorn_using_subcommand export" -s i -l ignore -d 'Regular expression pattern(s) applied to absolute paths of files to exclude from export process' -r
complete -c acorn -n "__fish_acorn_using_subcommand export" -s o -l output -d 'Path to output directory where the export artifacts should be saved' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand export" -l template -d 'Slide template for RevealJS presentations (default: chosen from the source)' -r
complete -c acorn -n "__fish_acorn_using_subcommand export" -l theme -d 'Theme for RevealJS presentations: acorn-dark, acorn-light, ornl or uswds (default: chosen by the template)' -r
complete -c acorn -n "__fish_acorn_using_subcommand export" -l plugins -d 'Built-in plugins a RevealJS presentation may use, separated by commas: menu, simplemenu, verticator, search, pointer, zoom, copycode, glossary, references, sequence, tablechart, math, highlight, markdown (default: all but simplemenu, each only when the slides need it)' -r
complete -c acorn -n "__fish_acorn_using_subcommand export" -l plugin-file -d 'Add a third-party plugin to RevealJS presentations; repeat for each .js, .css or .json settings file' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand export" -s S -l skip -d 'Skip one or more available export check categories' -r
complete -c acorn -n "__fish_acorn_using_subcommand export" -s r -l reference -d 'Path to reference file to be used when exporting to PowerPoint' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand export" -s s -l standard -d 'Metadata standard to validate against' -r
complete -c acorn -n "__fish_acorn_using_subcommand export" -l target -d 'Artifact target to export' -r -f -a "fact-sheet\t'US letter sized single page PDF document presenting a certain research activity data'
highlight\t'Single slide PowerPoint presentation for a certain research activity data'
poster\t'Poster sized presentation format intended for large printing and presentation'
updates\t'Standalone, since-filtered research activity logbook updates'"
complete -c acorn -n "__fish_acorn_using_subcommand export" -l since -d 'Inclusive RFC 3339 timestamp for updates exports' -r
complete -c acorn -n "__fish_acorn_using_subcommand export" -l from -d 'Metadata standard to use for source data inference (default: auto-detect)' -r
complete -c acorn -n "__fish_acorn_using_subcommand export" -l crosswalk-contact -d 'JSON or YAML contact required for Dublin Core or RAiD import; overrides options.crosswalk.contact' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand export" -l local-identifier -d 'Local RAD import identifier; overrides options.crosswalk.localIdentifier' -r
complete -c acorn -n "__fish_acorn_using_subcommand export" -l to -d 'Target metadata standard for crosswalk conversion' -r
complete -c acorn -n "__fish_acorn_using_subcommand export" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand export" -l browser-storage -d 'With --schema, print the schema of what the browser workspace keeps in local storage instead of a metadata standard'
complete -c acorn -n "__fish_acorn_using_subcommand export" -l combine -d 'Combine all export artifacts into a single artifact'
complete -c acorn -n "__fish_acorn_using_subcommand export" -l dry-run -l what-if -d 'Run export without making changes. Will print what would happen'
complete -c acorn -n "__fish_acorn_using_subcommand export" -l full-timestamp -d 'Show the full date and time in updates PDFs instead of month and day'
complete -c acorn -n "__fish_acorn_using_subcommand export" -l show-aspect-labels -d 'Show ASPECT attribute labels in exported charts'
complete -c acorn -n "__fish_acorn_using_subcommand export" -l show-aspect-scores -d 'Show ASPECT numeric scores in exported charts'
complete -c acorn -n "__fish_acorn_using_subcommand export" -s m -l merge-request -d 'Export files that were changed in a given merge request (Gitlab) or pull request (GitHub)'
complete -c acorn -n "__fish_acorn_using_subcommand export" -l schema -d 'Print JSON or YAML schema for the selected standard to stdout'
complete -c acorn -n "__fish_acorn_using_subcommand export" -l tools -d 'Export the canonical Needle-compatible ACORN tool catalog as tools.json'
complete -c acorn -n "__fish_acorn_using_subcommand export" -l no-notes -d 'Leave speaker notes and source paths out of RevealJS presentations; anyone with the file can read them otherwise'
complete -c acorn -n "__fish_acorn_using_subcommand export" -l no-plugins -d 'Leave every built-in plugin out of RevealJS presentations'
complete -c acorn -n "__fish_acorn_using_subcommand export" -l raw -d 'Suppress output from external commands while preserving ACORN output — useful for piping'
complete -c acorn -n "__fish_acorn_using_subcommand export" -l strict -d 'Fail if conversion loses data (only for crosswalk exports)'
complete -c acorn -n "__fish_acorn_using_subcommand export" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand export" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand export" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand export" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s b -l backend -d 'Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`' -r -f -a "acp\t'Run a local Agent Client Protocol process'
ollama\t'Call an Ollama server through its OpenAI-compatible HTTP API'
openai\t'Call an OpenAI-compatible HTTP endpoint'"
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s a -l agent -d 'ACP agent identifier; defaults to `opencode`' -r -f -a "opencode\t'Run OpenCode\'s native ACP server'
claude\t'Run the Claude Agent ACP adapter with tools disabled'
codex\t'Run the Codex ACP adapter'
copilot\t'Run GitHub Copilot CLI\'s native ACP server'"
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s E -l agent-executable -d 'Explicit ACP agent executable' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s W -l working-directory -d 'ACP session working directory' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s m -l model -d 'Model selector; required for OpenAI-compatible inference' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s u -l base-url -d 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s e -l endpoint-mode -d 'OpenAI-compatible endpoint shape' -r -f -a "chat-completions\t'Use `POST /v1/chat/completions`'
responses\t'Use `POST /v1/responses`'"
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s T -l timeout -d 'Maximum inference duration' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s c -l capability -d 'Select one capability ID; required to run a routed handler' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s j -l input-json -d 'Exact caller-supplied JSON object; required to run a routed handler' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s B -l binding -d 'Explicit configured executor binding ID' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s d -l destination -d 'Exact output destination for an authorized apply operation' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s L -l custom-location -d 'ModelKit directory, file:// URI, HTTP(S) manifest URI, or digest-pinned oci:// reference' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s t -l threshold -d 'Minimum calibrated confidence required before executing a tool (default: 0.8)' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s n -l max-rounds -d 'Maximum number of Needle tool-selection rounds (default: 8)' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s i -l interactive -d 'Keep a grounded, persistent conversation in the current terminal'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s r -l route -d 'Select one terminal native capability; unscoped requests preview only'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s R -l route-preview -d 'Preview a route without invoking its handler (implied when unscoped)'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s A -l apply -d 'Grant one exact mutating operation using the supplied capability, binding, arguments, and destination'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -a "run" -d 'Hydrate and run an embedded prompt or local Rhai script'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and not __fish_seen_subcommand_from run help" -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l data -d 'JSON object; omit the value to read standard input or use `--paste`' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l set -d 'Override one top-level scalar prompt-data value' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l format -d 'Serialization format for the prompt input-data block' -r -f -a "json\t'Pretty-printed JSON'
zon\t'Canonical ZON'"
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l output -d 'Command output format' -r -f -a "human\t'Human-readable text'
json\t'Machine-readable JSON'"
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l backend -d 'Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`' -r -f -a "acp\t'Run a local Agent Client Protocol process'
ollama\t'Call an Ollama server through its OpenAI-compatible HTTP API'
openai\t'Call an OpenAI-compatible HTTP endpoint'"
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l agent -d 'ACP agent identifier; defaults to `opencode`' -r -f -a "opencode\t'Run OpenCode\'s native ACP server'
claude\t'Run the Claude Agent ACP adapter with tools disabled'
codex\t'Run the Codex ACP adapter'
copilot\t'Run GitHub Copilot CLI\'s native ACP server'"
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l agent-executable -d 'Explicit ACP agent executable' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l working-directory -d 'ACP session working directory' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l model -d 'Model selector; required for OpenAI-compatible inference' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l base-url -d 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l endpoint-mode -d 'OpenAI-compatible endpoint shape' -r -f -a "chat-completions\t'Use `POST /v1/chat/completions`'
responses\t'Use `POST /v1/responses`'"
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l timeout -d 'Maximum inference duration' -r
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l dry-run -l what-if -d 'Preview the fully hydrated prompt without starting an inference backend'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l paste -d 'Read bare `--data` from the system clipboard'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -l no-tools -d 'Run the ACP agent without its own tools, in an empty temporary folder'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from run" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from help" -f -a "run" -d 'Hydrate and run an embedded prompt or local Rhai script'
complete -c acorn -n "__fish_acorn_using_subcommand infer; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s b -l backend -d 'Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`' -r -f -a "acp\t'Run a local Agent Client Protocol process'
ollama\t'Call an Ollama server through its OpenAI-compatible HTTP API'
openai\t'Call an OpenAI-compatible HTTP endpoint'"
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s a -l agent -d 'ACP agent identifier; defaults to `opencode`' -r -f -a "opencode\t'Run OpenCode\'s native ACP server'
claude\t'Run the Claude Agent ACP adapter with tools disabled'
codex\t'Run the Codex ACP adapter'
copilot\t'Run GitHub Copilot CLI\'s native ACP server'"
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s E -l agent-executable -d 'Explicit ACP agent executable' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s W -l working-directory -d 'ACP session working directory' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s m -l model -d 'Model selector; required for OpenAI-compatible inference' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s u -l base-url -d 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s e -l endpoint-mode -d 'OpenAI-compatible endpoint shape' -r -f -a "chat-completions\t'Use `POST /v1/chat/completions`'
responses\t'Use `POST /v1/responses`'"
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s T -l timeout -d 'Maximum inference duration' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s c -l capability -d 'Select one capability ID; required to run a routed handler' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s j -l input-json -d 'Exact caller-supplied JSON object; required to run a routed handler' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s B -l binding -d 'Explicit configured executor binding ID' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s d -l destination -d 'Exact output destination for an authorized apply operation' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s L -l custom-location -d 'ModelKit directory, file:// URI, HTTP(S) manifest URI, or digest-pinned oci:// reference' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s t -l threshold -d 'Minimum calibrated confidence required before executing a tool (default: 0.8)' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s n -l max-rounds -d 'Maximum number of Needle tool-selection rounds (default: 8)' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s i -l interactive -d 'Keep a grounded, persistent conversation in the current terminal'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s r -l route -d 'Select one terminal native capability; unscoped requests preview only'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s R -l route-preview -d 'Preview a route without invoking its handler (implied when unscoped)'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s A -l apply -d 'Grant one exact mutating operation using the supplied capability, binding, arguments, and destination'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -a "run" -d 'Hydrate and run an embedded prompt or local Rhai script'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and not __fish_seen_subcommand_from run help" -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l data -d 'JSON object; omit the value to read standard input or use `--paste`' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l set -d 'Override one top-level scalar prompt-data value' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l format -d 'Serialization format for the prompt input-data block' -r -f -a "json\t'Pretty-printed JSON'
zon\t'Canonical ZON'"
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l output -d 'Command output format' -r -f -a "human\t'Human-readable text'
json\t'Machine-readable JSON'"
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l backend -d 'Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`' -r -f -a "acp\t'Run a local Agent Client Protocol process'
ollama\t'Call an Ollama server through its OpenAI-compatible HTTP API'
openai\t'Call an OpenAI-compatible HTTP endpoint'"
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l agent -d 'ACP agent identifier; defaults to `opencode`' -r -f -a "opencode\t'Run OpenCode\'s native ACP server'
claude\t'Run the Claude Agent ACP adapter with tools disabled'
codex\t'Run the Codex ACP adapter'
copilot\t'Run GitHub Copilot CLI\'s native ACP server'"
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l agent-executable -d 'Explicit ACP agent executable' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l working-directory -d 'ACP session working directory' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l model -d 'Model selector; required for OpenAI-compatible inference' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l base-url -d 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l endpoint-mode -d 'OpenAI-compatible endpoint shape' -r -f -a "chat-completions\t'Use `POST /v1/chat/completions`'
responses\t'Use `POST /v1/responses`'"
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l timeout -d 'Maximum inference duration' -r
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l dry-run -l what-if -d 'Preview the fully hydrated prompt without starting an inference backend'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l paste -d 'Read bare `--data` from the system clipboard'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -l no-tools -d 'Run the ACP agent without its own tools, in an empty temporary folder'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from run" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from help" -f -a "run" -d 'Hydrate and run an embedded prompt or local Rhai script'
complete -c acorn -n "__fish_acorn_using_subcommand ask; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand format" -s b -l branch -d 'Format files that were changed in a given Git branch' -r
complete -c acorn -n "__fish_acorn_using_subcommand format" -s c -l commit -d 'Format files that were changed in a given Git commit' -r
complete -c acorn -n "__fish_acorn_using_subcommand format" -l config -d 'Path to application configuration containing Rhai quality gates' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand format" -l provider -d 'Enrichment provider(s); may be repeated or comma-delimited' -r
complete -c acorn -n "__fish_acorn_using_subcommand format" -l report -d 'Write what enrichment found to a JSON file. An existing file is replaced' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand format" -l evidence -d 'Document that a model may use as its only source for empty fields: text, Markdown, HTML, PDF or an office file. HTML is sent with its tags' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand format" -l inference -d 'Ask a model to propose text for fields that are still empty after enrichment. Works on one file at a time' -r -f -a "acp\t'Run a coding agent that is installed on this computer, with its tools turned off'
ollama\t'Call an Ollama server through its OpenAI-compatible HTTP API'
openai\t'Call an OpenAI-compatible HTTP endpoint'"
complete -c acorn -n "__fish_acorn_using_subcommand format" -l agent -d 'Coding agent used with `--inference acp` [default: opencode]' -r -f -a "opencode\t'Run OpenCode\'s native ACP server'
claude\t'Run the Claude Agent ACP adapter with tools disabled'
codex\t'Run the Codex ACP adapter'
copilot\t'Run GitHub Copilot CLI\'s native ACP server'"
complete -c acorn -n "__fish_acorn_using_subcommand format" -l agent-executable -d 'Path or command name of the agent\'s ACP program' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand format" -l model -d 'Model used with `--inference`. An agent uses its own default model unless you name one' -r
complete -c acorn -n "__fish_acorn_using_subcommand format" -l base-url -d 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`' -r
complete -c acorn -n "__fish_acorn_using_subcommand format" -l endpoint-mode -d 'OpenAI-compatible endpoint shape' -r -f -a "chat-completions\t'Use `POST /v1/chat/completions`'
responses\t'Use `POST /v1/responses`'"
complete -c acorn -n "__fish_acorn_using_subcommand format" -l timeout -d 'Maximum time for each model request, up to 10 minutes' -r
complete -c acorn -n "__fish_acorn_using_subcommand format" -l fuzzy -d 'Controlled-vocabulary fuzzy matching profile' -r -f -a "strict\t'Require high-confidence fuzzy matches'
off\t'Disable fuzzy scoring; exact, alias, identifier, and normalized matches remain enabled'
relaxed\t'Accept lower-confidence fuzzy matches while retaining ambiguity safeguards'"
complete -c acorn -n "__fish_acorn_using_subcommand format" -l filter -d 'Regex pattern applied to absolute paths of files to include in formatting process' -r
complete -c acorn -n "__fish_acorn_using_subcommand format" -s i -l ignore -d 'Regex pattern applied to absolute paths of files that determines whether they should be included in formatting process' -r
complete -c acorn -n "__fish_acorn_using_subcommand format" -s s -l standard -d 'Metadata standard to validate against' -r
complete -c acorn -n "__fish_acorn_using_subcommand format" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand format" -s d -l dry-run -l what-if -d 'Run format without making changes to target file(s). Will print a diff of changes'
complete -c acorn -n "__fish_acorn_using_subcommand format" -l enrich -d 'Fill missing metadata from public services after formatting, and show what was found'
complete -c acorn -n "__fish_acorn_using_subcommand format" -l interactive -d 'Review uncertain formatting decisions in an inline terminal session'
complete -c acorn -n "__fish_acorn_using_subcommand format" -l no-color -d 'Disable color in dry-run output'
complete -c acorn -n "__fish_acorn_using_subcommand format" -s m -l merge-request -d 'Format files that were changed in a given merge request (Gitlab) or pull request (GitHub)'
complete -c acorn -n "__fish_acorn_using_subcommand format" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand format" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand format" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand format" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -s b -l branch -d 'Format files that were changed in a given Git branch' -r
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -s c -l commit -d 'Format files that were changed in a given Git commit' -r
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l config -d 'Path to application configuration containing Rhai quality gates' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l provider -d 'Enrichment provider(s); may be repeated or comma-delimited' -r
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l report -d 'Write what enrichment found to a JSON file. An existing file is replaced' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l evidence -d 'Document that a model may use as its only source for empty fields: text, Markdown, HTML, PDF or an office file. HTML is sent with its tags' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l inference -d 'Ask a model to propose text for fields that are still empty after enrichment. Works on one file at a time' -r -f -a "acp\t'Run a coding agent that is installed on this computer, with its tools turned off'
ollama\t'Call an Ollama server through its OpenAI-compatible HTTP API'
openai\t'Call an OpenAI-compatible HTTP endpoint'"
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l agent -d 'Coding agent used with `--inference acp` [default: opencode]' -r -f -a "opencode\t'Run OpenCode\'s native ACP server'
claude\t'Run the Claude Agent ACP adapter with tools disabled'
codex\t'Run the Codex ACP adapter'
copilot\t'Run GitHub Copilot CLI\'s native ACP server'"
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l agent-executable -d 'Path or command name of the agent\'s ACP program' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l model -d 'Model used with `--inference`. An agent uses its own default model unless you name one' -r
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l base-url -d 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`' -r
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l endpoint-mode -d 'OpenAI-compatible endpoint shape' -r -f -a "chat-completions\t'Use `POST /v1/chat/completions`'
responses\t'Use `POST /v1/responses`'"
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l timeout -d 'Maximum time for each model request, up to 10 minutes' -r
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l fuzzy -d 'Controlled-vocabulary fuzzy matching profile' -r -f -a "strict\t'Require high-confidence fuzzy matches'
off\t'Disable fuzzy scoring; exact, alias, identifier, and normalized matches remain enabled'
relaxed\t'Accept lower-confidence fuzzy matches while retaining ambiguity safeguards'"
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l filter -d 'Regex pattern applied to absolute paths of files to include in formatting process' -r
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -s i -l ignore -d 'Regex pattern applied to absolute paths of files that determines whether they should be included in formatting process' -r
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -s s -l standard -d 'Metadata standard to validate against' -r
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -s d -l dry-run -l what-if -d 'Run format without making changes to target file(s). Will print a diff of changes'
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l enrich -d 'Fill missing metadata from public services after formatting, and show what was found'
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l interactive -d 'Review uncertain formatting decisions in an inline terminal session'
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -l no-color -d 'Disable color in dry-run output'
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -s m -l merge-request -d 'Format files that were changed in a given merge request (Gitlab) or pull request (GitHub)'
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand fmt" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l fuzzy -d 'Controlled-vocabulary fuzzy matching profile' -r -f -a "strict\t'Require high-confidence fuzzy matches'
off\t'Disable fuzzy scoring; exact, alias, identifier, and normalized matches remain enabled'
relaxed\t'Accept lower-confidence fuzzy matches while retaining ambiguity safeguards'"
complete -c acorn -n "__fish_acorn_using_subcommand gather" -s p -l poll-interval -d 'Set the interval used by watch polling' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l filter -d 'Regex pattern applied to absolute paths of files to include in processing' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -s i -l ignore -d 'Regex pattern applied to absolute paths of files that determines whether they should be included in processing' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l max-depth -d 'Maximum directory descendant depth to search; direct children have depth 1' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -s o -l output -d 'Write the report to a file instead of stdout' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l osti -d 'Search DOE CODE and return projects, people, or organizations' -r -f -a "projects\t'Software projects'
people\t'Developers and contributors'
organizations\t'Credited organizations'"
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l organization -d 'Restrict remote results to a credited organization' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l organization-role -d 'Organization relationship to match' -r -f -a "any\t'Any credited organization relationship'
site-owner\t'Submitting site'
research\t'Research organization'
sponsor\t'Sponsoring organization'
contributor\t'Contributing organization'
developer\t'Developing organization'"
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l lab -d 'Restrict results to a DOE laboratory and add its known ROR to persisted project candidates' -r -f -a "ames\t'[Ames National Laboratory](https://www.ameslab.gov/)'
anl\t'[Argonne National Laboratory](https://www.anl.gov/)'
bnl\t'[Brookhaven National Laboratory](https://www.bnl.gov/)'
fnal\t'[Fermi National Accelerator Laboratory](https://www.fnal.gov/)'
inl\t'[Idaho National Laboratory](https://inl.gov/)'
lbnl\t'[Lawrence Berkeley National Laboratory](https://www.lbl.gov/)'
llnl\t'[Lawrence Livermore National Laboratory](https://www.llnl.gov/)'
lanl\t'[Los Alamos National Laboratory](https://www.lanl.gov/)'
netl\t'[National Energy Technology Laboratory](https://www.netl.doe.gov/)'
nrel\t'[National Renewable Energy Laboratory](https://www.nrel.gov/)'
ornl\t'[Oak Ridge National Laboratory](https://www.ornl.gov/)'
pnnl\t'[Pacific Northwest National Laboratory](https://www.pnnl.gov/)'
pppl\t'[Princeton Plasma Physics Laboratory](https://www.pppl.gov/)'
snl\t'[Sandia National Laboratories](https://www.sandia.gov/)'
srnl\t'[Savannah River National Laboratory](https://www.srnl.gov/)'
slac\t'[SLAC National Accelerator Laboratory](https://www.slac.stanford.edu/)'
tjnaf\t'[Thomas Jefferson National Accelerator Facility](https://www.jlab.org/)'"
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l limit -d 'Number of upstream projects requested per page' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l offset -d 'Zero-based upstream project offset' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l format -d 'Structured report format; defaults to console for terminals and JSON for pipes or files' -r -f -a "console\t'Human-readable console table'
json\t'JavaScript Object Notation'
markdown\t'GitHub-Flavored Markdown'
yaml\t'YAML'"
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l report -d 'Write what enrichment found to a JSON file. An existing file is replaced' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l evidence -d 'Document that a model may use as its only source for empty fields: text, Markdown, HTML, PDF or an office file. HTML is sent with its tags' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l citation-format -d 'Citation format used for resolved DOI lines' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -s s -l standard -d 'Metadata standard to validate against' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l text -d 'Literal text to inspect; may be repeated' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l selector -d 'Map one field to a CSS selector; may be repeated for different fields' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l attribute -d 'Read an HTML attribute instead of the text of a selected field' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l require -d 'Fail when a selected field has no value; may be repeated' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l inference -d 'Ask a model to propose values for fields that are still empty' -r -f -a "acp\t'Run a coding agent that is installed on this computer, with its tools turned off'
ollama\t'Call an Ollama server through its OpenAI-compatible HTTP API'
openai\t'Call an OpenAI-compatible HTTP endpoint'"
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l agent -d 'Coding agent used with `--inference acp` [default: opencode]' -r -f -a "opencode\t'Run OpenCode\'s native ACP server'
claude\t'Run the Claude Agent ACP adapter with tools disabled'
codex\t'Run the Codex ACP adapter'
copilot\t'Run GitHub Copilot CLI\'s native ACP server'"
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l agent-executable -d 'Path or command name of the agent\'s ACP program' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l model -d 'Model used with `--inference`. An agent uses its own default model unless you name one' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l base-url -d 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l endpoint-mode -d 'OpenAI-compatible endpoint shape' -r -f -a "chat-completions\t'Use `POST /v1/chat/completions`'
responses\t'Use `POST /v1/responses`'"
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l timeout -d 'Maximum time for each model request, up to 10 minutes' -r
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l drafts -d 'Preview partial project drafts as JSON without database persistence'
complete -c acorn -n "__fish_acorn_using_subcommand gather" -s m -l merge-request -d 'Process files that were changed in a given merge request (GitLab) or pull request (GitHub)'
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l all -d 'Retrieve every matching upstream project page'
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l raw -d 'Print identifiers as plain text, or enriched RAD candidates as JSON lines with `--enrich`'
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l enrich -d 'Fill missing metadata of gathered research activities from public services, and show what was found'
complete -c acorn -n "__fish_acorn_using_subcommand gather" -s t -l terse -d 'Use compact check output and suppress the discovery table'
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l resolve -d 'Resolve supported identifiers through their metadata providers'
complete -c acorn -n "__fish_acorn_using_subcommand gather" -l scrape -d 'Extract research activity fields from HTML pages with explicit CSS selectors'
complete -c acorn -n "__fish_acorn_using_subcommand gather" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand gather" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand gather" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand gather" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l fuzzy -d 'Controlled-vocabulary fuzzy matching profile' -r -f -a "strict\t'Require high-confidence fuzzy matches'
off\t'Disable fuzzy scoring; exact, alias, identifier, and normalized matches remain enabled'
relaxed\t'Accept lower-confidence fuzzy matches while retaining ambiguity safeguards'"
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -s p -l poll-interval -d 'Set the interval used by watch polling' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l filter -d 'Regex pattern applied to absolute paths of files to include in processing' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -s i -l ignore -d 'Regex pattern applied to absolute paths of files that determines whether they should be included in processing' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l max-depth -d 'Maximum directory descendant depth to search; direct children have depth 1' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -s o -l output -d 'Write the report to a file instead of stdout' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l osti -d 'Search DOE CODE and return projects, people, or organizations' -r -f -a "projects\t'Software projects'
people\t'Developers and contributors'
organizations\t'Credited organizations'"
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l organization -d 'Restrict remote results to a credited organization' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l organization-role -d 'Organization relationship to match' -r -f -a "any\t'Any credited organization relationship'
site-owner\t'Submitting site'
research\t'Research organization'
sponsor\t'Sponsoring organization'
contributor\t'Contributing organization'
developer\t'Developing organization'"
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l lab -d 'Restrict results to a DOE laboratory and add its known ROR to persisted project candidates' -r -f -a "ames\t'[Ames National Laboratory](https://www.ameslab.gov/)'
anl\t'[Argonne National Laboratory](https://www.anl.gov/)'
bnl\t'[Brookhaven National Laboratory](https://www.bnl.gov/)'
fnal\t'[Fermi National Accelerator Laboratory](https://www.fnal.gov/)'
inl\t'[Idaho National Laboratory](https://inl.gov/)'
lbnl\t'[Lawrence Berkeley National Laboratory](https://www.lbl.gov/)'
llnl\t'[Lawrence Livermore National Laboratory](https://www.llnl.gov/)'
lanl\t'[Los Alamos National Laboratory](https://www.lanl.gov/)'
netl\t'[National Energy Technology Laboratory](https://www.netl.doe.gov/)'
nrel\t'[National Renewable Energy Laboratory](https://www.nrel.gov/)'
ornl\t'[Oak Ridge National Laboratory](https://www.ornl.gov/)'
pnnl\t'[Pacific Northwest National Laboratory](https://www.pnnl.gov/)'
pppl\t'[Princeton Plasma Physics Laboratory](https://www.pppl.gov/)'
snl\t'[Sandia National Laboratories](https://www.sandia.gov/)'
srnl\t'[Savannah River National Laboratory](https://www.srnl.gov/)'
slac\t'[SLAC National Accelerator Laboratory](https://www.slac.stanford.edu/)'
tjnaf\t'[Thomas Jefferson National Accelerator Facility](https://www.jlab.org/)'"
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l limit -d 'Number of upstream projects requested per page' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l offset -d 'Zero-based upstream project offset' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l format -d 'Structured report format; defaults to console for terminals and JSON for pipes or files' -r -f -a "console\t'Human-readable console table'
json\t'JavaScript Object Notation'
markdown\t'GitHub-Flavored Markdown'
yaml\t'YAML'"
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l report -d 'Write what enrichment found to a JSON file. An existing file is replaced' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l evidence -d 'Document that a model may use as its only source for empty fields: text, Markdown, HTML, PDF or an office file. HTML is sent with its tags' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l citation-format -d 'Citation format used for resolved DOI lines' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -s s -l standard -d 'Metadata standard to validate against' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l text -d 'Literal text to inspect; may be repeated' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l selector -d 'Map one field to a CSS selector; may be repeated for different fields' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l attribute -d 'Read an HTML attribute instead of the text of a selected field' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l require -d 'Fail when a selected field has no value; may be repeated' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l inference -d 'Ask a model to propose values for fields that are still empty' -r -f -a "acp\t'Run a coding agent that is installed on this computer, with its tools turned off'
ollama\t'Call an Ollama server through its OpenAI-compatible HTTP API'
openai\t'Call an OpenAI-compatible HTTP endpoint'"
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l agent -d 'Coding agent used with `--inference acp` [default: opencode]' -r -f -a "opencode\t'Run OpenCode\'s native ACP server'
claude\t'Run the Claude Agent ACP adapter with tools disabled'
codex\t'Run the Codex ACP adapter'
copilot\t'Run GitHub Copilot CLI\'s native ACP server'"
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l agent-executable -d 'Path or command name of the agent\'s ACP program' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l model -d 'Model used with `--inference`. An agent uses its own default model unless you name one' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l base-url -d 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l endpoint-mode -d 'OpenAI-compatible endpoint shape' -r -f -a "chat-completions\t'Use `POST /v1/chat/completions`'
responses\t'Use `POST /v1/responses`'"
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l timeout -d 'Maximum time for each model request, up to 10 minutes' -r
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l drafts -d 'Preview partial project drafts as JSON without database persistence'
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -s m -l merge-request -d 'Process files that were changed in a given merge request (GitLab) or pull request (GitHub)'
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l all -d 'Retrieve every matching upstream project page'
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l raw -d 'Print identifiers as plain text, or enriched RAD candidates as JSON lines with `--enrich`'
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l enrich -d 'Fill missing metadata of gathered research activities from public services, and show what was found'
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -s t -l terse -d 'Use compact check output and suppress the discovery table'
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l resolve -d 'Resolve supported identifiers through their metadata providers'
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -l scrape -d 'Extract research activity fields from HTML pages with explicit CSS selectors'
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand harvest" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -s c -l config -d 'Path to configuration file (JSON, JSONC, or YAML)' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -l filter -d 'Regular expression patterns used to include files' -r
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -s i -l ignore -d 'Regular expression patterns used to exclude files' -r
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -s o -l output -d 'Directory where imported content is saved' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -l archive-format -d 'Force archive handling and bypass content inference' -r -f -a "7z\t'7-Zip archive'
tar\t'Uncompressed TAR archive'
tar.gz\t'Gzip-compressed TAR archive'
zip\t'ZIP archive'"
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -s f -l flatten -d 'Save imported files directly beneath the output directory'
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -s C -l clobber -d 'Replace existing files or directories at selected output paths'
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -a "model" -d 'Import model metadata into the local database'
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -a "spec" -d 'Import endpoint resources from an API specification'
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -a "openapi" -d 'Import endpoint resources from an API specification'
complete -c acorn -n "__fish_acorn_using_subcommand import; and not __fish_seen_subcommand_from model spec openapi help" -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from model" -l model-file -d 'URI or local path to a model list file' -r
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from model" -s c -l config -d 'Path to an application configuration file listing models' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from model" -l search-limit -d 'Maximum number of Hugging Face repositories to search' -r
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from model" -l minimum-popularity -d 'Minimum downloads required for a GGUF fallback repository' -r
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from model" -l sync -d 'Synchronize resolved models with configured inference applications' -r -f -a "all\t'Synchronize all eligible targets'
opencode\t'Synchronize OpenCode only'
llama-swap\t'Synchronize llama-swap only'
vscode\t'Synchronize VS Code only'
goose\t'Synchronize Goose CLI only'"
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from model" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from model" -l no-fallback -d 'Disable automatic GGUF fallback repository discovery'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from model" -l interactive -d 'Open an interactive picker when fallback finds multiple repositories'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from model" -l force -d 'Assume synchronized models exist under the models directory'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from model" -l dry-run -l what-if -d 'Preview resolution and synchronization without writes'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from model" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from model" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from model" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from model" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from spec" -l name -d 'Endpoint template name to place on the generated object' -r
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from spec" -l domain -d 'API domain for the generated endpoint object' -r
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from spec" -l root -d 'Optional API root path for the generated endpoint object' -r
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from spec" -l auth-token -d 'Optional bearer token value for the generated endpoint object' -r
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from spec" -s o -l output -d 'Write generated endpoint JSON to this file' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from spec" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from spec" -l dry-run -l what-if -d 'Print generated endpoint JSON without writing a file'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from spec" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from spec" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from spec" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from spec" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from openapi" -l name -d 'Endpoint template name to place on the generated object' -r
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from openapi" -l domain -d 'API domain for the generated endpoint object' -r
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from openapi" -l root -d 'Optional API root path for the generated endpoint object' -r
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from openapi" -l auth-token -d 'Optional bearer token value for the generated endpoint object' -r
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from openapi" -s o -l output -d 'Write generated endpoint JSON to this file' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from openapi" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from openapi" -l dry-run -l what-if -d 'Print generated endpoint JSON without writing a file'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from openapi" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from openapi" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from openapi" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from openapi" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from help" -f -a "model" -d 'Import model metadata into the local database'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from help" -f -a "spec" -d 'Import endpoint resources from an API specification'
complete -c acorn -n "__fish_acorn_using_subcommand import; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -s c -l config -d 'Path to configuration file (JSON, JSONC, or YAML)' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -l filter -d 'Regular expression patterns used to include files' -r
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -s i -l ignore -d 'Regular expression patterns used to exclude files' -r
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -s o -l output -d 'Directory where imported content is saved' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -l archive-format -d 'Force archive handling and bypass content inference' -r -f -a "7z\t'7-Zip archive'
tar\t'Uncompressed TAR archive'
tar.gz\t'Gzip-compressed TAR archive'
zip\t'ZIP archive'"
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -s f -l flatten -d 'Save imported files directly beneath the output directory'
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -s C -l clobber -d 'Replace existing files or directories at selected output paths'
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -a "model" -d 'Import model metadata into the local database'
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -a "spec" -d 'Import endpoint resources from an API specification'
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -a "openapi" -d 'Import endpoint resources from an API specification'
complete -c acorn -n "__fish_acorn_using_subcommand load; and not __fish_seen_subcommand_from model spec openapi help" -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from model" -l model-file -d 'URI or local path to a model list file' -r
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from model" -s c -l config -d 'Path to an application configuration file listing models' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from model" -l search-limit -d 'Maximum number of Hugging Face repositories to search' -r
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from model" -l minimum-popularity -d 'Minimum downloads required for a GGUF fallback repository' -r
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from model" -l sync -d 'Synchronize resolved models with configured inference applications' -r -f -a "all\t'Synchronize all eligible targets'
opencode\t'Synchronize OpenCode only'
llama-swap\t'Synchronize llama-swap only'
vscode\t'Synchronize VS Code only'
goose\t'Synchronize Goose CLI only'"
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from model" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from model" -l no-fallback -d 'Disable automatic GGUF fallback repository discovery'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from model" -l interactive -d 'Open an interactive picker when fallback finds multiple repositories'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from model" -l force -d 'Assume synchronized models exist under the models directory'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from model" -l dry-run -l what-if -d 'Preview resolution and synchronization without writes'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from model" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from model" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from model" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from model" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from spec" -l name -d 'Endpoint template name to place on the generated object' -r
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from spec" -l domain -d 'API domain for the generated endpoint object' -r
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from spec" -l root -d 'Optional API root path for the generated endpoint object' -r
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from spec" -l auth-token -d 'Optional bearer token value for the generated endpoint object' -r
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from spec" -s o -l output -d 'Write generated endpoint JSON to this file' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from spec" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from spec" -l dry-run -l what-if -d 'Print generated endpoint JSON without writing a file'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from spec" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from spec" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from spec" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from spec" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from openapi" -l name -d 'Endpoint template name to place on the generated object' -r
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from openapi" -l domain -d 'API domain for the generated endpoint object' -r
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from openapi" -l root -d 'Optional API root path for the generated endpoint object' -r
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from openapi" -l auth-token -d 'Optional bearer token value for the generated endpoint object' -r
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from openapi" -s o -l output -d 'Write generated endpoint JSON to this file' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from openapi" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from openapi" -l dry-run -l what-if -d 'Print generated endpoint JSON without writing a file'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from openapi" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from openapi" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from openapi" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from openapi" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from help" -f -a "model" -d 'Import model metadata into the local database'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from help" -f -a "spec" -d 'Import endpoint resources from an API specification'
complete -c acorn -n "__fish_acorn_using_subcommand load; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and not __fish_seen_subcommand_from review run export deliver stage inspect apply help" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand intake; and not __fish_seen_subcommand_from review run export deliver stage inspect apply help" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and not __fish_seen_subcommand_from review run export deliver stage inspect apply help" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and not __fish_seen_subcommand_from review run export deliver stage inspect apply help" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and not __fish_seen_subcommand_from review run export deliver stage inspect apply help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and not __fish_seen_subcommand_from review run export deliver stage inspect apply help" -f -a "review" -d 'Capture remote intake, review exact items, then admit only the selection'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and not __fish_seen_subcommand_from review run export deliver stage inspect apply help" -f -a "run" -d 'Graduate a local index, or poll the configured GitLab intake worker'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and not __fish_seen_subcommand_from review run export deliver stage inspect apply help" -f -a "export" -d 'Export a reviewed project change as a unified diff and JSON receipt'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and not __fish_seen_subcommand_from review run export deliver stage inspect apply help" -f -a "deliver" -d 'Deliver ready durable callback intents once, without running a bot'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and not __fish_seen_subcommand_from review run export deliver stage inspect apply help" -f -a "stage" -d 'Stage JSONL from a local path, file URI, or GitLab file URL for local review'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and not __fish_seen_subcommand_from review run export deliver stage inspect apply help" -f -a "inspect" -d 'Inspect a staged batch, including project routes and proposed diffs'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and not __fish_seen_subcommand_from review run export deliver stage inspect apply help" -f -a "apply" -d 'Apply one staged proposal or reviewed batch'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and not __fish_seen_subcommand_from review run export deliver stage inspect apply help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from review" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from review" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from review" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from review" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from review" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from review" -f -a "candidate" -d 'Review or admit one discovery draft to an explicitly selected local SQLite database'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from review" -f -a "admit" -d 'Admit retained selected items without running workers or callbacks'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from review" -f -a "capture" -d 'Fetch one bounded source without opening or modifying the operation queue'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from review" -f -a "sources" -d 'Inspect source and existing database identity offline before capture'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from review" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from run" -l accept -d 'Accept a reviewed entry; repeat for multiple entries. Requires the preview digest' -r
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from run" -l config -d 'Explicit ACRE configuration for the GitLab worker; mutually exclusive with --index' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from run" -l expected-digest -d 'Require the exact SHA-256 digest from a previous preview, including when using --force' -r
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from run" -l index -d 'Local JSON, JSONC, YAML, or ZONF index to graduate; mutually exclusive with --config' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from run" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from run" -l dry-run -d 'Preview local graduation without writing, even when combined with --force or --interactive'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from run" -l force -d 'Accept every eligible local graduation without prompting; preserves validation and backups'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from run" -l interactive -d 'Select local promotions with Yes / No buttons and confirm the final write'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from run" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from run" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from run" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from run" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from export" -l config -d 'Explicit ACRE configuration used for admission' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from export" -l submission-id -d 'Stable UUID from the submission envelope' -r
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from export" -l output -d 'Destination for the UTF-8 unified diff' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from export" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from export" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from export" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from export" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from export" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from deliver" -l config -d 'Explicit ACRE configuration used for intake and reporting' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from deliver" -l review -d 'Exact JSON review produced by --preview' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from deliver" -l sha256 -d 'SHA-256 shown by the reviewed preview' -r
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from deliver" -l callback-id -d 'Exact reviewed callback identity; repeat to select multiple callbacks' -r
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from deliver" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from deliver" -l preview -d 'Inspect eligible callbacks without changing the queue or contacting destinations'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from deliver" -l receipts -d 'Read durable outcomes for a prior reviewed selection without sending'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from deliver" -l yes -d 'Confirm the exact selected callback POSTs'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from deliver" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from deliver" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from deliver" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from deliver" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from stage" -l config -d 'Explicit ACRE configuration with local folder destinations' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from stage" -l source -d 'LF-terminated JSONL source: local path, file:///path, or https://host/project/-/raw/ref/path' -r
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from stage" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from stage" -l batch -d 'Stage all lines as one reviewable multi-project batch'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from stage" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from stage" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from stage" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from stage" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from inspect" -l config -d 'Explicit ACRE configuration used for staging' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from inspect" -l batch-id -d 'Stable ID returned by `intake stage --batch`' -r
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from inspect" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from inspect" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from inspect" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from inspect" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from inspect" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from apply" -l config -d 'Explicit ACRE configuration used for staging' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from apply" -l submission-id -d 'Stable UUID from the submission envelope' -r
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from apply" -l batch-id -d 'Stable ID returned by `intake stage --batch`' -r
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from apply" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from apply" -l yes -d 'Confirm the reviewed proposal or batch without prompting (required when input or output is redirected)'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from apply" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from apply" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from apply" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from apply" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from help" -f -a "review" -d 'Capture remote intake, review exact items, then admit only the selection'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from help" -f -a "run" -d 'Graduate a local index, or poll the configured GitLab intake worker'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from help" -f -a "export" -d 'Export a reviewed project change as a unified diff and JSON receipt'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from help" -f -a "deliver" -d 'Deliver ready durable callback intents once, without running a bot'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from help" -f -a "stage" -d 'Stage JSONL from a local path, file URI, or GitLab file URL for local review'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from help" -f -a "inspect" -d 'Inspect a staged batch, including project routes and proposed diffs'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from help" -f -a "apply" -d 'Apply one staged proposal or reviewed batch'
complete -c acorn -n "__fish_acorn_using_subcommand intake; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand link" -s b -l branch -d 'Process files that were changed in a given Git branch' -r
complete -c acorn -n "__fish_acorn_using_subcommand link" -s c -l commit -d 'Process files that were changed in a given Git commit' -r
complete -c acorn -n "__fish_acorn_using_subcommand link" -l config -d 'Path to application configuration containing Rhai quality gates' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand link" -s i -l ignore -d 'Regex pattern applied to absolute paths of files that determines whether they should be included in processing' -r
complete -c acorn -n "__fish_acorn_using_subcommand link" -s s -l standard -d 'Metadata standard to validate against' -r
complete -c acorn -n "__fish_acorn_using_subcommand link" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand link" -s d -l dry-run -l what-if -d 'Run link without making changes to target file(s). Will print a diff of changes'
complete -c acorn -n "__fish_acorn_using_subcommand link" -s m -l merge-request -d 'Processes files that were changed in a given merge request (Gitlab) or pull request (GitHub)'
complete -c acorn -n "__fish_acorn_using_subcommand link" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand link" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand link" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand link" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and not __fish_seen_subcommand_from call list help" -l config -d 'Explicit application configuration; otherwise use project discovery' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and not __fish_seen_subcommand_from call list help" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and not __fish_seen_subcommand_from call list help" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and not __fish_seen_subcommand_from call list help" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and not __fish_seen_subcommand_from call list help" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and not __fish_seen_subcommand_from call list help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and not __fish_seen_subcommand_from call list help" -f -a "call" -d 'Call one configured and currently advertised MCP tool'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and not __fish_seen_subcommand_from call list help" -f -a "list" -d 'List configured tools currently advertised by one MCP server'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and not __fish_seen_subcommand_from call list help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from call" -l arguments -d 'JSON object supplied as MCP tool arguments' -r
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from call" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from call" -l allow-mutation -d 'Permit tools configured with mutation, destructive, or filesystem-write effects'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from call" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from call" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from call" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from call" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from list" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from list" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from list" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from list" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from list" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from help" -f -a "call" -d 'Call one configured and currently advertised MCP tool'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from help" -f -a "list" -d 'List configured tools currently advertised by one MCP server'
complete -c acorn -n "__fish_acorn_using_subcommand mcp; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand report" -l prepared -d 'Review or publish retained request.json and report.pdf bytes without regenerating the PDF' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand report" -l reviewed-digest -d 'Exact digest returned by the prepared report dry run; required before publication' -r
complete -c acorn -n "__fish_acorn_using_subcommand report" -s c -l config -d 'Application configuration containing PowerAutomate project mappings' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand report" -l commit -d 'Exact merged default-branch commit used as report input' -r
complete -c acorn -n "__fish_acorn_using_subcommand report" -l from -d 'Inclusive lower bound: YYYY-MM-DD, DDMMM, MMM, or RFC 3339 timestamp with an offset' -r
complete -c acorn -n "__fish_acorn_using_subcommand report" -l format -d 'Generate PDF, PowerPoint, or both; repeat or separate values with commas' -r -f -a "pdf\t'PDF report and its existing publication flow'
powerpoint\t'Local PowerPoint presentation'"
complete -c acorn -n "__fish_acorn_using_subcommand report" -l through -d 'Exclusive upper bound; MMM includes its final day. Defaults to the end of --from MMM' -r
complete -c acorn -n "__fish_acorn_using_subcommand report" -l root -d 'Repository checkout root containing configured project paths' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand report" -s o -l output -d 'Directory for generated reports and failure diagnostics' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand report" -l project -d 'Restrict reporting to selected configured project identifiers' -r
complete -c acorn -n "__fish_acorn_using_subcommand report" -l reference -d 'PowerPoint reference template, relative to each selected project index' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand report" -l pipeline-id -d 'GitLab pipeline identifier recorded in the manifest' -r
complete -c acorn -n "__fish_acorn_using_subcommand report" -l job-id -d 'GitLab job identifier recorded in the manifest' -r
complete -c acorn -n "__fish_acorn_using_subcommand report" -l chrome-path -d 'Path to Chromium executable used for PDF rendering' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand report" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand report" -l combine -d 'Write one local PDF containing the title, selected projects, and final legend'
complete -c acorn -n "__fish_acorn_using_subcommand report" -l full-timestamp -d 'Show the full date and time in report PDFs instead of month and day'
complete -c acorn -n "__fish_acorn_using_subcommand report" -l dry-run -l what-if -d 'Generate local artifacts and manifests without GitLab publication or callbacks'
complete -c acorn -n "__fish_acorn_using_subcommand report" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand report" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand report" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand report" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand say" -l wrap -d 'Maximum text width before wrapping to a new line' -r
complete -c acorn -n "__fish_acorn_using_subcommand say" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand say" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand say" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand say" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand say" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand swhid" -l kind -d 'Object source to calculate' -r -f -a "auto\t'Infer a local file or directory'
content\t'Local file content'
directory\t'Local directory traversal'
git-blob\t'Git blob selected by REFERENCE'
git-tree\t'Git tree selected by REFERENCE'
revision\t'Git commit selected by REFERENCE'
release\t'Annotated Git tag named by REFERENCE'
snapshot\t'Local Git branches and tags'"
complete -c acorn -n "__fish_acorn_using_subcommand swhid" -s r -l reference -d 'Git revision expression or annotated tag name' -r
complete -c acorn -n "__fish_acorn_using_subcommand swhid" -l verify -d 'Verify the calculated core object against this SWHID' -r
complete -c acorn -n "__fish_acorn_using_subcommand swhid" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand swhid" -l raw -d 'Print only the calculated identifier'
complete -c acorn -n "__fish_acorn_using_subcommand swhid" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand swhid" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand swhid" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand swhid" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand skill" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand skill" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand skill" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand skill" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand skill" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and not __fish_seen_subcommand_from assistant bot grpc mcp rpc help" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand serve; and not __fish_seen_subcommand_from assistant bot grpc mcp rpc help" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and not __fish_seen_subcommand_from assistant bot grpc mcp rpc help" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and not __fish_seen_subcommand_from assistant bot grpc mcp rpc help" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and not __fish_seen_subcommand_from assistant bot grpc mcp rpc help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and not __fish_seen_subcommand_from assistant bot grpc mcp rpc help" -f -a "assistant" -d 'Assistant service for Oakley'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and not __fish_seen_subcommand_from assistant bot grpc mcp rpc help" -f -a "bot" -d 'Webhook/API bot server that polls GitLab for merge request note events'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and not __fish_seen_subcommand_from assistant bot grpc mcp rpc help" -f -a "grpc" -d 'Authenticated Protobuf/gRPC server'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and not __fish_seen_subcommand_from assistant bot grpc mcp rpc help" -f -a "mcp" -d 'Model context protocol (MCP) server'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and not __fish_seen_subcommand_from assistant bot grpc mcp rpc help" -f -a "rpc" -d 'Authenticated JSON-RPC HTTP server'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and not __fish_seen_subcommand_from assistant bot grpc mcp rpc help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -l access-file -d 'File holding the access bearer that Oakley\'s settings ask for' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -l agent -d 'Answer through an agent installed on this computer, with its tools turned off: claude, codex, copilot or opencode' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -l base-url -d 'Base URL of an OpenAI-compatible provider: HTTPS, or HTTP on this computer [default: http://127.0.0.1:11434/v1, Ollama]' -r -f
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -l bind -d 'Address to listen on [default: 127.0.0.1:8787]' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -l executable -d 'Path or command name of the agent\'s ACP program [default: claude-agent-acp, codex-acp, copilot or opencode]' -r -f -a "(__fish_complete_command)"
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -l model -d 'Model name sent to the provider or agent; required with --base-url [default: llama3.1:8b, or the agent\'s own choice]' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -l origin -d 'Exact browser origin allowed to call the service; repeat for more [default: https://acorn.ornl.gov, the published web app]' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -l privacy-notice -d 'Replace the notice that Oakley shows before asking for consent. The default says where messages go, which is usually enough' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -l profile -d 'Assistant that apps other than Oakley can open: general, research or a configured one; repeat for more [default: the configured ones]' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -l provider -d 'Model provider: openai-compatible, acp for an installed agent, or fixture for fixed test replies [default: openai-compatible with --base-url, acp with --agent, or the configured one]' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -l provider-key-file -d 'File holding the provider key' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -l print-access -d 'Print the access bearer first when standard output is not a terminal. A terminal always shows it'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -l supervised -d 'Take the settings as one line of JSON on standard input, and stop when that input closes. acornd starts the service this way'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from assistant" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -s b -l bind -d 'Address and port for the bot HTTP server to bind to' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -s p -l port -d 'Port for the bot HTTP server to bind to' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -l after -d 'Initial ISO 8601 timestamp to start polling from' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -l poll-interval -d 'Polling interval in seconds' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -s R -l runtime -d 'Container runtime (docker, podman, apptainer)' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -l event-source -d 'Event delivery source' -r -f -a "poll\t'Poll GitLab\'s Events API'
webhook\t'Receive authenticated GitLab webhooks'
hybrid\t'Receive webhooks and retain polling as best-effort reconciliation'"
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -l public-url -d 'Externally reachable HTTPS base URL for webhook delivery' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -l config -d 'Application configuration containing deployment-owned workflow policy' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -l host -d 'SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias)' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -l context -d 'Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -l register-webhook -d 'Register the project webhook before starting'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -s d -l detach -d 'Run as detached container/service instead of foreground/in-process'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from bot" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from grpc" -l bind -d 'Address for the authenticated gRPC endpoint' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from grpc" -l host -d 'SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias)' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from grpc" -l context -d 'Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from grpc" -s R -l runtime -d 'Container runtime for detached execution' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from grpc" -l tls-cert -d 'PEM-encoded TLS certificate chain' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from grpc" -l tls-key -d 'PEM-encoded TLS private key' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from grpc" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from grpc" -l allow-mutation -d 'Enable registered mutating operations'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from grpc" -s d -l detach -d 'Run as detached container/service instead of foreground/in-process'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from grpc" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from grpc" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from grpc" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from grpc" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from mcp" -l host -d 'SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias)' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from mcp" -l context -d 'Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from mcp" -s R -l runtime -d 'Container runtime for detached execution' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from mcp" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from mcp" -l allow-mutation -d 'Enable persistent mutating tools'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from mcp" -s d -l detach -d 'Run as detached container/service instead of foreground/in-process'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from mcp" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from mcp" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from mcp" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from mcp" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from rpc" -l bind -d 'Address for the authenticated JSON-RPC HTTP endpoint' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from rpc" -l host -d 'SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias)' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from rpc" -l context -d 'Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from rpc" -s R -l runtime -d 'Container runtime for detached execution' -r
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from rpc" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from rpc" -l allow-mutation -d 'Enable registered mutating operations'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from rpc" -s d -l detach -d 'Run as detached container/service instead of foreground/in-process'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from rpc" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from rpc" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from rpc" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from rpc" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from help" -f -a "assistant" -d 'Assistant service for Oakley'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from help" -f -a "bot" -d 'Webhook/API bot server that polls GitLab for merge request note events'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from help" -f -a "grpc" -d 'Authenticated Protobuf/gRPC server'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from help" -f -a "mcp" -d 'Model context protocol (MCP) server'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from help" -f -a "rpc" -d 'Authenticated JSON-RPC HTTP server'
complete -c acorn -n "__fish_acorn_using_subcommand serve; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -s c -l config -d 'Path to ACORN configuration file (JSON, JSONC, or YAML)' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l model-file -d 'URI or local path to a model list file' -r
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l models-dir -d 'Default directory where downloaded model weights live (overrides config)' -r -f -a "(__fish_complete_directories)"
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l opencode-config -d 'Path to OpenCode configuration file (overrides config)' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l llama-swap-config -d 'Path to llama-swap configuration file (overrides config)' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l vscode-config -d 'Path to VS Code `chatLanguageModels.json` (overrides config)' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l vscode-mcp-config -d 'Path to VS Code workspace `mcp.json` (overrides default)' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l goose-config -d 'Path to Goose CLI `config.yaml` (overrides config)' -r -F
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l force -d 'Bypass command detection for explicitly included targets'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l assume-models -d 'Assume configured models exist without checking directories or GGUF files'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l no-fallback -d 'Disable resolution through previously downloaded GGUF fallback repositories'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l opencode -d 'Include OpenCode configuration synchronization'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l llama-swap -d 'Include llama-swap configuration synchronization'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l vscode -d 'Include VS Code custom endpoint configuration synchronization'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l goose -d 'Include Goose CLI configuration synchronization'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l mcp -d 'Configure the ACORN MCP server in selected compatible clients'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l dry-run -l what-if -d 'Preview changes without writing any files'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l no-color -d 'Disable color in dry-run output'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -l prune -d 'Remove stale managed models from target configurations'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand sync" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand tui" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand tui" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand tui" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand tui" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand tui" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and not __fish_seen_subcommand_from automation check check-safe hook manifest help" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand exec; and not __fish_seen_subcommand_from automation check check-safe hook manifest help" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and not __fish_seen_subcommand_from automation check check-safe hook manifest help" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and not __fish_seen_subcommand_from automation check check-safe hook manifest help" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and not __fish_seen_subcommand_from automation check check-safe hook manifest help" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and not __fish_seen_subcommand_from automation check check-safe hook manifest help" -f -a "automation" -d 'Run a trusted local Rhai automation script'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and not __fish_seen_subcommand_from automation check check-safe hook manifest help" -f -a "check" -d 'Evaluate a script against supplied input and render findings'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and not __fish_seen_subcommand_from automation check check-safe hook manifest help" -f -a "check-safe" -d 'Check Rhai source without evaluating it'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and not __fish_seen_subcommand_from automation check check-safe hook manifest help" -f -a "hook" -d 'Validate or evaluate a manifest-authorized workflow hook'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and not __fish_seen_subcommand_from automation check check-safe hook manifest help" -f -a "manifest" -d 'Validate executable-hook deployment manifests'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and not __fish_seen_subcommand_from automation check check-safe hook manifest help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from automation" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from automation" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from automation" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from automation" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from automation" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from check" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from check" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from check" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from check" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from check" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from check-safe" -l format -d 'Output format (json or markdown)' -r
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from check-safe" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from check-safe" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from check-safe" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from check-safe" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from check-safe" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from hook" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from hook" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from hook" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from hook" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from hook" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from hook" -f -a "apply" -d 'Apply exact retained hook proposals after explicit review'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from hook" -f -a "check" -d 'Evaluate one hook without applying its proposals'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from hook" -f -a "review" -d 'Inspect capabilities, or evaluate against an exact prior inspection'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from hook" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from manifest" -l watch-mode -d 'Select automatic, native, or polling watch behavior' -r -f -a "auto\t'Prefer native notifications and use polling when required'
native\t'Require native filesystem notifications'
poll\t'Poll local and network sources'"
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from manifest" -s w -l watch -d 'Re-run check or gather when input content changes'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from manifest" -s v -l verbose -d 'Increase logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from manifest" -s q -l quiet -d 'Decrease logging verbosity'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from manifest" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from manifest" -f -a "check" -d 'Parse and validate a script manifest'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from manifest" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from help" -f -a "automation" -d 'Run a trusted local Rhai automation script'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from help" -f -a "check" -d 'Evaluate a script against supplied input and render findings'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from help" -f -a "check-safe" -d 'Check Rhai source without evaluating it'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from help" -f -a "hook" -d 'Validate or evaluate a manifest-authorized workflow hook'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from help" -f -a "manifest" -d 'Validate executable-hook deployment manifests'
complete -c acorn -n "__fish_acorn_using_subcommand exec; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "check" -d 'Perform static analysis on research activity data and apply standardized best practices'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "create" -d 'Create research resources like GitLab runners, MCP servers, etc.'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "daemon" -d 'Manage the ACORN daemon and its configured jobs locally or over SSH'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "doctor" -d 'Diagnose and correct system requirements for using acorn'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "diff" -d 'Compare files semantically or calculate pairwise similarity'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "download" -d 'Download research activity data from buckets or model weights for local inference'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "export" -d 'Export research activity data to a specific target'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "infer" -d 'Run bounded inference through Needle or a configured prompt backend'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "format" -d 'Formats supported metadata standards in place (inherently includes some elements of `acorn check`)'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "gather" -d 'Gather persistent identifiers from documents, URLs, or text'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "import" -d 'Import external metadata into ACORN'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "intake" -d 'Process Power Automate JSONL intake and reviewed project changes'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "link" -d 'Add linked data context to research activity data'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "mcp" -d 'Discover and invoke allowlisted tools on configured MCP servers'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "report" -d 'Generate bounded artifacts and publish immutable GitLab packages'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "say" -d 'Show Oakley saying the supplied text.'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "swhid" -d 'Calculate or verify a Software Hash Identifier (SWHID)'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "skill" -d 'Print the embedded ACORN skill path and copy agent instructions to clipboard'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "serve" -d 'Start a server (assistant, bot, MCP, etc.)'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "sync" -d 'Synchronize local inference configuration from ACORN model entries'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "tui" -d 'Launch the interactive terminal user interface (TUI)'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "exec" -d 'Execute constrained Rhai extensions'
complete -c acorn -n "__fish_acorn_using_subcommand help; and not __fish_seen_subcommand_from check create daemon doctor diff download export infer format gather import intake link mcp report say swhid skill serve sync tui exec help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from create" -f -a "mcp" -d 'Model context provider (MCP) server'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from create" -f -a "runner" -d 'GitLab runner'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from create" -f -a "bot" -d 'Bot server container'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from create" -f -a "secret" -d 'Cryptographically secure 256-bit secret'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "verify-bundle" -d 'Verify a signed paired release archive without installing it'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "install" -d 'Install or update the daemon service with a configuration file'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "uninstall" -d 'Remove the registered user service'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "start" -d 'Start the registered user service'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "stop" -d 'Stop the registered user service'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "restart" -d 'Restart the registered user service'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "service-status" -d 'Show the user service manager\'s status, and the assistant service\'s state when acornd runs one'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "list" -d 'List configured daemon jobs'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "status" -d 'Show a job and its latest run'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "history" -d 'Show a job\'s recent runs'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "run" -d 'Queue a job immediately'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "pause" -d 'Pause a configured job'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "resume" -d 'Resume a configured job'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from daemon" -f -a "reload" -d 'Reload configured jobs atomically'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from download" -f -a "chromium" -d 'Install the pinned Chromium build used by PDF export'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from download" -f -a "model" -d 'Download model weights for use with ACORN research harnesses and local inference'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from download" -f -a "needle" -d 'Download and verify the pinned Needle 3 engine, model, and license for this platform'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from download" -f -a "reviewed" -d 'Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from download" -f -a "vale" -d 'Install the pinned Vale build used by prose analysis'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from infer" -f -a "run" -d 'Hydrate and run an embedded prompt or local Rhai script'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from import" -f -a "model" -d 'Import model metadata into the local database'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from import" -f -a "spec" -d 'Import endpoint resources from an API specification'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from intake" -f -a "review" -d 'Capture remote intake, review exact items, then admit only the selection'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from intake" -f -a "run" -d 'Graduate a local index, or poll the configured GitLab intake worker'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from intake" -f -a "export" -d 'Export a reviewed project change as a unified diff and JSON receipt'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from intake" -f -a "deliver" -d 'Deliver ready durable callback intents once, without running a bot'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from intake" -f -a "stage" -d 'Stage JSONL from a local path, file URI, or GitLab file URL for local review'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from intake" -f -a "inspect" -d 'Inspect a staged batch, including project routes and proposed diffs'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from intake" -f -a "apply" -d 'Apply one staged proposal or reviewed batch'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from mcp" -f -a "call" -d 'Call one configured and currently advertised MCP tool'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from mcp" -f -a "list" -d 'List configured tools currently advertised by one MCP server'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from serve" -f -a "assistant" -d 'Assistant service for Oakley'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from serve" -f -a "bot" -d 'Webhook/API bot server that polls GitLab for merge request note events'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from serve" -f -a "grpc" -d 'Authenticated Protobuf/gRPC server'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from serve" -f -a "mcp" -d 'Model context protocol (MCP) server'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from serve" -f -a "rpc" -d 'Authenticated JSON-RPC HTTP server'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from exec" -f -a "automation" -d 'Run a trusted local Rhai automation script'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from exec" -f -a "check" -d 'Evaluate a script against supplied input and render findings'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from exec" -f -a "check-safe" -d 'Check Rhai source without evaluating it'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from exec" -f -a "hook" -d 'Validate or evaluate a manifest-authorized workflow hook'
complete -c acorn -n "__fish_acorn_using_subcommand help; and __fish_seen_subcommand_from exec" -f -a "manifest" -d 'Validate executable-hook deployment manifests'
