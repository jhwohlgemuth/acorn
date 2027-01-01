
using namespace System.Management.Automation
using namespace System.Management.Automation.Language

Register-ArgumentCompleter -Native -CommandName 'acorn' -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)

    $commandElements = $commandAst.CommandElements
    $command = @(
        'acorn'
        for ($i = 1; $i -lt $commandElements.Count; $i++) {
            $element = $commandElements[$i]
            if ($element -isnot [StringConstantExpressionAst] -or
                $element.StringConstantType -ne [StringConstantType]::BareWord -or
                $element.Value.StartsWith('-') -or
                $element.Value -eq $wordToComplete) {
                break
        }
        $element.Value
    }) -join ';'

    $completions = @(switch ($command) {
        'acorn' {
            [CompletionResult]::new('--database-backend', '--database-backend', [CompletionResultType]::ParameterName, 'Select database backend (`sqlite` or `duckdb`) for local cache/history storage')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Override local database path (defaults to cache directory when omitted)')
            [CompletionResult]::new('--database-path', '--database-path', [CompletionResultType]::ParameterName, 'Override local database path (defaults to cache directory when omitted)')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Set the interval used by watch polling and Vale sync retries')
            [CompletionResult]::new('--poll-interval', '--poll-interval', [CompletionResultType]::ParameterName, 'Set the interval used by watch polling and Vale sync retries')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Limit concurrent work used for parallel processing')
            [CompletionResult]::new('--threads', '--threads', [CompletionResultType]::ParameterName, 'Limit concurrent work used for parallel processing')
            [CompletionResult]::new('--cache-ttl', '--cache-ttl', [CompletionResultType]::ParameterName, 'Override default cache TTL (in seconds). Default is 2592000 (30 days)')
            [CompletionResult]::new('--show-completions', '--show-completions', [CompletionResultType]::ParameterName, 'Write a shell completion script to standard output')
            [CompletionResult]::new('-N', '-N ', [CompletionResultType]::ParameterName, 'Disable local database initialization at startup')
            [CompletionResult]::new('--no-local-database', '--no-local-database', [CompletionResultType]::ParameterName, 'Disable local database initialization at startup')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Launch interactive terminal user interface (TUI)')
            [CompletionResult]::new('--interactive', '--interactive', [CompletionResultType]::ParameterName, 'Launch interactive terminal user interface (TUI)')
            [CompletionResult]::new('-X', '-X ', [CompletionResultType]::ParameterName, 'Prevent communication with the internet - intended for disconnected local environments')
            [CompletionResult]::new('--offline', '--offline', [CompletionResultType]::ParameterName, 'Prevent communication with the internet - intended for disconnected local environments')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--clear-cache', '--clear-cache', [CompletionResultType]::ParameterName, 'Clear database cache data and downloaded Chromium artifacts')
            [CompletionResult]::new('--clear-logs', '--clear-logs', [CompletionResultType]::ParameterName, 'Clear ACORN-managed application audit logs')
            [CompletionResult]::new('--reset-database', '--reset-database', [CompletionResultType]::ParameterName, 'Clear all data from database (all tables)')
            [CompletionResult]::new('--no-clear-cache', '--no-clear-cache', [CompletionResultType]::ParameterName, 'Disable automatic cache cleanup on startup (expires old cache entries)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--markdown-help', '--markdown-help', [CompletionResultType]::ParameterName, 'markdown-help')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('-V', '-V ', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Perform static analysis on research activity data and apply standardized best practices')
            [CompletionResult]::new('lint', 'lint', [CompletionResultType]::ParameterValue, 'Perform static analysis on research activity data and apply standardized best practices')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create research resources like GitLab runners, MCP servers, etc.')
            [CompletionResult]::new('daemon', 'daemon', [CompletionResultType]::ParameterValue, 'Manage the ACORN daemon and its configured jobs locally or over SSH')
            [CompletionResult]::new('doctor', 'doctor', [CompletionResultType]::ParameterValue, 'Diagnose and correct system requirements for using acorn')
            [CompletionResult]::new('diff', 'diff', [CompletionResultType]::ParameterValue, 'Compare files semantically or calculate pairwise similarity')
            [CompletionResult]::new('download', 'download', [CompletionResultType]::ParameterValue, 'Download research activity data from buckets or model weights for local inference')
            [CompletionResult]::new('fetch', 'fetch', [CompletionResultType]::ParameterValue, 'Download research activity data from buckets or model weights for local inference')
            [CompletionResult]::new('pull', 'pull', [CompletionResultType]::ParameterValue, 'Download research activity data from buckets or model weights for local inference')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export research activity data to a specific target')
            [CompletionResult]::new('infer', 'infer', [CompletionResultType]::ParameterValue, 'Run bounded inference through Needle or a configured prompt backend')
            [CompletionResult]::new('ask', 'ask', [CompletionResultType]::ParameterValue, 'Run bounded inference through Needle or a configured prompt backend')
            [CompletionResult]::new('format', 'format', [CompletionResultType]::ParameterValue, 'Formats supported metadata standards in place (inherently includes some elements of `acorn check`)')
            [CompletionResult]::new('fmt', 'fmt', [CompletionResultType]::ParameterValue, 'Formats supported metadata standards in place (inherently includes some elements of `acorn check`)')
            [CompletionResult]::new('gather', 'gather', [CompletionResultType]::ParameterValue, 'Gather persistent identifiers from documents, URLs, or text')
            [CompletionResult]::new('harvest', 'harvest', [CompletionResultType]::ParameterValue, 'Gather persistent identifiers from documents, URLs, or text')
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'Import external metadata into ACORN')
            [CompletionResult]::new('load', 'load', [CompletionResultType]::ParameterValue, 'Import external metadata into ACORN')
            [CompletionResult]::new('intake', 'intake', [CompletionResultType]::ParameterValue, 'Process Power Automate JSONL intake and reviewed project changes')
            [CompletionResult]::new('link', 'link', [CompletionResultType]::ParameterValue, 'Add linked data context to research activity data')
            [CompletionResult]::new('mcp', 'mcp', [CompletionResultType]::ParameterValue, 'Discover and invoke allowlisted tools on configured MCP servers')
            [CompletionResult]::new('report', 'report', [CompletionResultType]::ParameterValue, 'Generate bounded artifacts and publish immutable GitLab packages')
            [CompletionResult]::new('say', 'say', [CompletionResultType]::ParameterValue, 'Show Oakley saying the supplied text.')
            [CompletionResult]::new('swhid', 'swhid', [CompletionResultType]::ParameterValue, 'Calculate or verify a Software Hash Identifier (SWHID)')
            [CompletionResult]::new('skill', 'skill', [CompletionResultType]::ParameterValue, 'Print the embedded ACORN skill path and copy agent instructions to clipboard')
            [CompletionResult]::new('serve', 'serve', [CompletionResultType]::ParameterValue, 'Start a server (assistant, bot, MCP, etc.)')
            [CompletionResult]::new('sync', 'sync', [CompletionResultType]::ParameterValue, 'Synchronize local inference configuration from ACORN model entries')
            [CompletionResult]::new('tui', 'tui', [CompletionResultType]::ParameterValue, 'Launch the interactive terminal user interface (TUI)')
            [CompletionResult]::new('exec', 'exec', [CompletionResultType]::ParameterValue, 'Execute constrained Rhai extensions')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;check' {
            [CompletionResult]::new('-b', '-b', [CompletionResultType]::ParameterName, 'Check files that were changed in a given Git branch')
            [CompletionResult]::new('--branch', '--branch', [CompletionResultType]::ParameterName, 'Check files that were changed in a given Git branch')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Check files that were changed in a given Git commit or commit range')
            [CompletionResult]::new('--commit', '--commit', [CompletionResultType]::ParameterName, 'Check files that were changed in a given Git commit or commit range')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to application configuration containing Rhai quality gates')
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Set the interval used by watch polling and analyzer sync retries')
            [CompletionResult]::new('--poll-interval', '--poll-interval', [CompletionResultType]::ParameterName, 'Set the interval used by watch polling and analyzer sync retries')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) applied to absolute paths of files to include during checks')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Force the file format used for standard input or clipboard text')
            [CompletionResult]::new('--fuzzy', '--fuzzy', [CompletionResultType]::ParameterName, 'Controlled-vocabulary fuzzy matching profile used by prose checks')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) applied to absolute paths of files to exclude from checking')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) applied to absolute paths of files to exclude from checking')
            [CompletionResult]::new('-S', '-S ', [CompletionResultType]::ParameterName, 'Skip one or more available check categories')
            [CompletionResult]::new('--skip', '--skip', [CompletionResultType]::ParameterName, 'Skip one or more available check categories')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('--standard', '--standard', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Readability test to use')
            [CompletionResult]::new('--readability-test', '--readability-test', [CompletionResultType]::ParameterName, 'Readability test to use')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Check and suggestion output format')
            [CompletionResult]::new('--backend', '--backend', [CompletionResultType]::ParameterName, 'Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`')
            [CompletionResult]::new('--agent', '--agent', [CompletionResultType]::ParameterName, 'ACP agent identifier; defaults to `opencode`')
            [CompletionResult]::new('--agent-executable', '--agent-executable', [CompletionResultType]::ParameterName, 'Explicit ACP agent executable')
            [CompletionResult]::new('--working-directory', '--working-directory', [CompletionResultType]::ParameterName, 'ACP session working directory')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Model selector; required for OpenAI-compatible inference')
            [CompletionResult]::new('--base-url', '--base-url', [CompletionResultType]::ParameterName, 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`')
            [CompletionResult]::new('--endpoint-mode', '--endpoint-mode', [CompletionResultType]::ParameterName, 'OpenAI-compatible endpoint shape')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Maximum inference duration')
            [CompletionResult]::new('--vale-directory', '--vale-directory', [CompletionResultType]::ParameterName, 'Existing Vale installation directory containing the executable and `.vale.ini`')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--paste', '--paste', [CompletionResultType]::ParameterName, 'Check text copied to the system clipboard')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Disable website checks that require internet connection')
            [CompletionResult]::new('--disable-website-checks', '--disable-website-checks', [CompletionResultType]::ParameterName, 'Disable website checks that require internet connection')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Include all check results, including suggestions and info messages')
            [CompletionResult]::new('-e', '-e', [CompletionResultType]::ParameterName, 'Exit on first error')
            [CompletionResult]::new('--exit-on-first-error', '--exit-on-first-error', [CompletionResultType]::ParameterName, 'Exit on first error')
            [CompletionResult]::new('--ignore-sync-failure', '--ignore-sync-failure', [CompletionResultType]::ParameterName, 'Continue watch mode when the prose analyzer cannot be synchronized')
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Format files that were changed in a given merge request (Gitlab) or pull request (GitHub)')
            [CompletionResult]::new('--merge-request', '--merge-request', [CompletionResultType]::ParameterName, 'Format files that were changed in a given merge request (Gitlab) or pull request (GitHub)')
            [CompletionResult]::new('--no-fail', '--no-fail', [CompletionResultType]::ParameterName, 'Prevent `acorn check` from exiting with a non-zero exit code when errors are found')
            [CompletionResult]::new('--raw', '--raw', [CompletionResultType]::ParameterName, 'Suppress output from external commands (e.g., Vale) while preserving ACORN output — useful for piping')
            [CompletionResult]::new('--skip-verify-checksum', '--skip-verify-checksum', [CompletionResultType]::ParameterName, 'Skip checksum verification when downloading files (e.g., downloading Vale to perform static analysis of prose) > CAUTION: Use at your own risk')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Use compact output format instead of detailed output')
            [CompletionResult]::new('--terse', '--terse', [CompletionResultType]::ParameterName, 'Use compact output format instead of detailed output')
            [CompletionResult]::new('--suggest-fixes', '--suggest-fixes', [CompletionResultType]::ParameterName, 'Ask the configured inference backend for bounded, non-executable fix proposals')
            [CompletionResult]::new('--no-tools', '--no-tools', [CompletionResultType]::ParameterName, 'Run the ACP agent without its own tools, in an empty temporary folder')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;lint' {
            [CompletionResult]::new('-b', '-b', [CompletionResultType]::ParameterName, 'Check files that were changed in a given Git branch')
            [CompletionResult]::new('--branch', '--branch', [CompletionResultType]::ParameterName, 'Check files that were changed in a given Git branch')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Check files that were changed in a given Git commit or commit range')
            [CompletionResult]::new('--commit', '--commit', [CompletionResultType]::ParameterName, 'Check files that were changed in a given Git commit or commit range')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to application configuration containing Rhai quality gates')
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Set the interval used by watch polling and analyzer sync retries')
            [CompletionResult]::new('--poll-interval', '--poll-interval', [CompletionResultType]::ParameterName, 'Set the interval used by watch polling and analyzer sync retries')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) applied to absolute paths of files to include during checks')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Force the file format used for standard input or clipboard text')
            [CompletionResult]::new('--fuzzy', '--fuzzy', [CompletionResultType]::ParameterName, 'Controlled-vocabulary fuzzy matching profile used by prose checks')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) applied to absolute paths of files to exclude from checking')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) applied to absolute paths of files to exclude from checking')
            [CompletionResult]::new('-S', '-S ', [CompletionResultType]::ParameterName, 'Skip one or more available check categories')
            [CompletionResult]::new('--skip', '--skip', [CompletionResultType]::ParameterName, 'Skip one or more available check categories')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('--standard', '--standard', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Readability test to use')
            [CompletionResult]::new('--readability-test', '--readability-test', [CompletionResultType]::ParameterName, 'Readability test to use')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Check and suggestion output format')
            [CompletionResult]::new('--backend', '--backend', [CompletionResultType]::ParameterName, 'Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`')
            [CompletionResult]::new('--agent', '--agent', [CompletionResultType]::ParameterName, 'ACP agent identifier; defaults to `opencode`')
            [CompletionResult]::new('--agent-executable', '--agent-executable', [CompletionResultType]::ParameterName, 'Explicit ACP agent executable')
            [CompletionResult]::new('--working-directory', '--working-directory', [CompletionResultType]::ParameterName, 'ACP session working directory')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Model selector; required for OpenAI-compatible inference')
            [CompletionResult]::new('--base-url', '--base-url', [CompletionResultType]::ParameterName, 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`')
            [CompletionResult]::new('--endpoint-mode', '--endpoint-mode', [CompletionResultType]::ParameterName, 'OpenAI-compatible endpoint shape')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Maximum inference duration')
            [CompletionResult]::new('--vale-directory', '--vale-directory', [CompletionResultType]::ParameterName, 'Existing Vale installation directory containing the executable and `.vale.ini`')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--paste', '--paste', [CompletionResultType]::ParameterName, 'Check text copied to the system clipboard')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Disable website checks that require internet connection')
            [CompletionResult]::new('--disable-website-checks', '--disable-website-checks', [CompletionResultType]::ParameterName, 'Disable website checks that require internet connection')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Include all check results, including suggestions and info messages')
            [CompletionResult]::new('-e', '-e', [CompletionResultType]::ParameterName, 'Exit on first error')
            [CompletionResult]::new('--exit-on-first-error', '--exit-on-first-error', [CompletionResultType]::ParameterName, 'Exit on first error')
            [CompletionResult]::new('--ignore-sync-failure', '--ignore-sync-failure', [CompletionResultType]::ParameterName, 'Continue watch mode when the prose analyzer cannot be synchronized')
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Format files that were changed in a given merge request (Gitlab) or pull request (GitHub)')
            [CompletionResult]::new('--merge-request', '--merge-request', [CompletionResultType]::ParameterName, 'Format files that were changed in a given merge request (Gitlab) or pull request (GitHub)')
            [CompletionResult]::new('--no-fail', '--no-fail', [CompletionResultType]::ParameterName, 'Prevent `acorn check` from exiting with a non-zero exit code when errors are found')
            [CompletionResult]::new('--raw', '--raw', [CompletionResultType]::ParameterName, 'Suppress output from external commands (e.g., Vale) while preserving ACORN output — useful for piping')
            [CompletionResult]::new('--skip-verify-checksum', '--skip-verify-checksum', [CompletionResultType]::ParameterName, 'Skip checksum verification when downloading files (e.g., downloading Vale to perform static analysis of prose) > CAUTION: Use at your own risk')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Use compact output format instead of detailed output')
            [CompletionResult]::new('--terse', '--terse', [CompletionResultType]::ParameterName, 'Use compact output format instead of detailed output')
            [CompletionResult]::new('--suggest-fixes', '--suggest-fixes', [CompletionResultType]::ParameterName, 'Ask the configured inference backend for bounded, non-executable fix proposals')
            [CompletionResult]::new('--no-tools', '--no-tools', [CompletionResultType]::ParameterName, 'Run the ACP agent without its own tools, in an empty temporary folder')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;create' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('mcp', 'mcp', [CompletionResultType]::ParameterValue, 'Model context provider (MCP) server')
            [CompletionResult]::new('runner', 'runner', [CompletionResultType]::ParameterValue, 'GitLab runner')
            [CompletionResult]::new('bot', 'bot', [CompletionResultType]::ParameterValue, 'Bot server container')
            [CompletionResult]::new('secret', 'secret', [CompletionResultType]::ParameterValue, 'Cryptographically secure 256-bit secret')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;create;mcp' {
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'MCPB destination')
            [CompletionResult]::new('--binary', '--binary', [CompletionResultType]::ParameterName, 'Executable to package; defaults to the running ACORN executable')
            [CompletionResult]::new('--platform', '--platform', [CompletionResultType]::ParameterName, 'Target platform; required when packaging another executable')
            [CompletionResult]::new('--kitfile', '--kitfile', [CompletionResultType]::ParameterName, 'Authoring Kitfile to update after creating the bundle')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--clobber', '--clobber', [CompletionResultType]::ParameterName, 'Replace an existing regular bundle')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Validate and print the plan without writing files')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Validate and print the plan without writing files')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;create;runner' {
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Path to configuration file for creating the resource')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to configuration file for creating the resource')
            [CompletionResult]::new('--description', '--description', [CompletionResultType]::ParameterName, 'Runner description (alternative to providing a configuration file)')
            [CompletionResult]::new('-g', '-g', [CompletionResultType]::ParameterName, 'GitLab group ID to create a runner for (alternative to providing a configuration file)')
            [CompletionResult]::new('--group', '--group', [CompletionResultType]::ParameterName, 'GitLab group ID to create a runner for (alternative to providing a configuration file)')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'GitLab repository domain override for runner creation (e.g., code.ornl.gov)')
            [CompletionResult]::new('--repo', '--repo', [CompletionResultType]::ParameterName, 'GitLab repository domain override for runner creation (e.g., code.ornl.gov)')
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'GitLab project ID to create a runner for (alternative to providing a configuration file)')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'GitLab project ID to create a runner for (alternative to providing a configuration file)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Runner container name for container executors; shell runners use --description')
            [CompletionResult]::new('--name', '--name', [CompletionResultType]::ParameterName, 'Runner container name for container executors; shell runners use --description')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Hosting server location (for use during registration)')
            [CompletionResult]::new('--server', '--server', [CompletionResultType]::ParameterName, 'Hosting server location (for use during registration)')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Tags to register the runner with (alternative to providing a configuration file)')
            [CompletionResult]::new('--tags', '--tags', [CompletionResultType]::ParameterName, 'Tags to register the runner with (alternative to providing a configuration file)')
            [CompletionResult]::new('-R', '-R ', [CompletionResultType]::ParameterName, 'Runner runtime override (docker, podman, apptainer, shell, and others). Defaults to the configured executor or Docker')
            [CompletionResult]::new('--runtime', '--runtime', [CompletionResultType]::ParameterName, 'Runner runtime override (docker, podman, apptainer, shell, and others). Defaults to the configured executor or Docker')
            [CompletionResult]::new('--host', '--host', [CompletionResultType]::ParameterName, 'SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias)')
            [CompletionResult]::new('--context', '--context', [CompletionResultType]::ParameterName, 'Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--no-config', '--no-config', [CompletionResultType]::ParameterName, 'Use only command-line arguments without discovering an application configuration')
            [CompletionResult]::new('-u', '-u', [CompletionResultType]::ParameterName, 'Whether this runner can pick up jobs without matching tags (alternative to providing a configuration file)')
            [CompletionResult]::new('--untagged', '--untagged', [CompletionResultType]::ParameterName, 'Whether this runner can pick up jobs without matching tags (alternative to providing a configuration file)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;create;bot' {
            [CompletionResult]::new('-b', '-b', [CompletionResultType]::ParameterName, 'Address and port for the bot HTTP server to bind to')
            [CompletionResult]::new('--bind', '--bind', [CompletionResultType]::ParameterName, 'Address and port for the bot HTTP server to bind to')
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Port for the bot HTTP server to bind to')
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Port for the bot HTTP server to bind to')
            [CompletionResult]::new('--after', '--after', [CompletionResultType]::ParameterName, 'Initial ISO 8601 timestamp to start polling from')
            [CompletionResult]::new('--poll-interval', '--poll-interval', [CompletionResultType]::ParameterName, 'Polling interval in seconds')
            [CompletionResult]::new('-R', '-R ', [CompletionResultType]::ParameterName, 'Container runtime (docker, podman, apptainer)')
            [CompletionResult]::new('--runtime', '--runtime', [CompletionResultType]::ParameterName, 'Container runtime (docker, podman, apptainer)')
            [CompletionResult]::new('--event-source', '--event-source', [CompletionResultType]::ParameterName, 'Event delivery source')
            [CompletionResult]::new('--public-url', '--public-url', [CompletionResultType]::ParameterName, 'Externally reachable HTTPS base URL for webhook delivery')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Application configuration containing deployment-owned workflow policy')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Container name (defaults to `acorn-bot-{identifier}`)')
            [CompletionResult]::new('--name', '--name', [CompletionResultType]::ParameterName, 'Container name (defaults to `acorn-bot-{identifier}`)')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Acorn Docker image to use for the bot container')
            [CompletionResult]::new('--image', '--image', [CompletionResultType]::ParameterName, 'Acorn Docker image to use for the bot container')
            [CompletionResult]::new('-D', '-D ', [CompletionResultType]::ParameterName, 'GitLab domain override (e.g., code.ornl.gov)')
            [CompletionResult]::new('--domain', '--domain', [CompletionResultType]::ParameterName, 'GitLab domain override (e.g., code.ornl.gov)')
            [CompletionResult]::new('--volume', '--volume', [CompletionResultType]::ParameterName, 'Persistent named volume for bot state')
            [CompletionResult]::new('--config-volume', '--config-volume', [CompletionResultType]::ParameterName, 'Existing configuration volume containing .acorn, mounted read-only instead of the local config path')
            [CompletionResult]::new('--host', '--host', [CompletionResultType]::ParameterName, 'SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias)')
            [CompletionResult]::new('--context', '--context', [CompletionResultType]::ParameterName, 'Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--register-webhook', '--register-webhook', [CompletionResultType]::ParameterName, 'Register the project webhook before starting')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Run as detached container/service instead of foreground/in-process')
            [CompletionResult]::new('--detach', '--detach', [CompletionResultType]::ParameterName, 'Run as detached container/service instead of foreground/in-process')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;create;secret' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--paste', '--paste', [CompletionResultType]::ParameterName, 'Copy the generated value to the system clipboard')
            [CompletionResult]::new('--clipboard', '--clipboard', [CompletionResultType]::ParameterName, 'Copy the generated value to the system clipboard')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;create;help' {
            [CompletionResult]::new('mcp', 'mcp', [CompletionResultType]::ParameterValue, 'Model context provider (MCP) server')
            [CompletionResult]::new('runner', 'runner', [CompletionResultType]::ParameterValue, 'GitLab runner')
            [CompletionResult]::new('bot', 'bot', [CompletionResultType]::ParameterValue, 'Bot server container')
            [CompletionResult]::new('secret', 'secret', [CompletionResultType]::ParameterValue, 'Cryptographically secure 256-bit secret')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;create;help;mcp' {
            break
        }
        'acorn;create;help;runner' {
            break
        }
        'acorn;create;help;bot' {
            break
        }
        'acorn;create;help;secret' {
            break
        }
        'acorn;create;help;help' {
            break
        }
        'acorn;daemon' {
            [CompletionResult]::new('--host', '--host', [CompletionResultType]::ParameterName, 'SSH host or alias for remote daemon management')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('verify-bundle', 'verify-bundle', [CompletionResultType]::ParameterValue, 'Verify a signed paired release archive without installing it')
            [CompletionResult]::new('install', 'install', [CompletionResultType]::ParameterValue, 'Install or update the daemon service with a configuration file')
            [CompletionResult]::new('uninstall', 'uninstall', [CompletionResultType]::ParameterValue, 'Remove the registered user service')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start the registered user service')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop the registered user service')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Restart the registered user service')
            [CompletionResult]::new('service-status', 'service-status', [CompletionResultType]::ParameterValue, 'Show the user service manager''s status, and the assistant service''s state when acornd runs one')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List configured daemon jobs')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show a job and its latest run')
            [CompletionResult]::new('history', 'history', [CompletionResultType]::ParameterValue, 'Show a job''s recent runs')
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Queue a job immediately')
            [CompletionResult]::new('pause', 'pause', [CompletionResultType]::ParameterValue, 'Pause a configured job')
            [CompletionResult]::new('resume', 'resume', [CompletionResultType]::ParameterValue, 'Resume a configured job')
            [CompletionResult]::new('reload', 'reload', [CompletionResultType]::ParameterValue, 'Reload configured jobs atomically')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;daemon;verify-bundle' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;daemon;install' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'ACRE configuration path')
            [CompletionResult]::new('--bundle', '--bundle', [CompletionResultType]::ParameterName, 'Signed paired acorn/acornd release archive to stage and activate')
            [CompletionResult]::new('--release-url', '--release-url', [CompletionResultType]::ParameterName, 'Public package registry base URL for a remote signed bundle')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--linger', '--linger', [CompletionResultType]::ParameterName, 'Ask logind to keep this user''s service manager after logout')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;daemon;uninstall' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;daemon;start' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;daemon;stop' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;daemon;restart' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;daemon;service-status' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'ACRE configuration path used to locate the local listener')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;daemon;list' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'ACRE configuration path used to locate the local listener')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;daemon;status' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'ACRE configuration path used to locate the local listener')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;daemon;history' {
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Maximum number of runs, up to 100')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'ACRE configuration path used to locate the local listener')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;daemon;run' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'ACRE configuration path used to locate the local listener')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;daemon;pause' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'ACRE configuration path used to locate the local listener')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;daemon;resume' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'ACRE configuration path used to locate the local listener')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;daemon;reload' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'ACRE configuration path used to locate the local listener')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;daemon;help' {
            [CompletionResult]::new('verify-bundle', 'verify-bundle', [CompletionResultType]::ParameterValue, 'Verify a signed paired release archive without installing it')
            [CompletionResult]::new('install', 'install', [CompletionResultType]::ParameterValue, 'Install or update the daemon service with a configuration file')
            [CompletionResult]::new('uninstall', 'uninstall', [CompletionResultType]::ParameterValue, 'Remove the registered user service')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start the registered user service')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop the registered user service')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Restart the registered user service')
            [CompletionResult]::new('service-status', 'service-status', [CompletionResultType]::ParameterValue, 'Show the user service manager''s status, and the assistant service''s state when acornd runs one')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List configured daemon jobs')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show a job and its latest run')
            [CompletionResult]::new('history', 'history', [CompletionResultType]::ParameterValue, 'Show a job''s recent runs')
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Queue a job immediately')
            [CompletionResult]::new('pause', 'pause', [CompletionResultType]::ParameterValue, 'Pause a configured job')
            [CompletionResult]::new('resume', 'resume', [CompletionResultType]::ParameterValue, 'Resume a configured job')
            [CompletionResult]::new('reload', 'reload', [CompletionResultType]::ParameterValue, 'Reload configured jobs atomically')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;daemon;help;verify-bundle' {
            break
        }
        'acorn;daemon;help;install' {
            break
        }
        'acorn;daemon;help;uninstall' {
            break
        }
        'acorn;daemon;help;start' {
            break
        }
        'acorn;daemon;help;stop' {
            break
        }
        'acorn;daemon;help;restart' {
            break
        }
        'acorn;daemon;help;service-status' {
            break
        }
        'acorn;daemon;help;list' {
            break
        }
        'acorn;daemon;help;status' {
            break
        }
        'acorn;daemon;help;history' {
            break
        }
        'acorn;daemon;help;run' {
            break
        }
        'acorn;daemon;help;pause' {
            break
        }
        'acorn;daemon;help;resume' {
            break
        }
        'acorn;daemon;help;reload' {
            break
        }
        'acorn;daemon;help;help' {
            break
        }
        'acorn;doctor' {
            [CompletionResult]::new('--fix-id', '--fix-id', [CompletionResultType]::ParameterName, 'Apply one current registered host repair matching the separately reviewed digest')
            [CompletionResult]::new('--reviewed-digest', '--reviewed-digest', [CompletionResultType]::ParameterName, 'SHA-256 from the matching --preview-fixes result; changed host plans are refused')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Select one or more available diagnostic checks')
            [CompletionResult]::new('--check', '--check', [CompletionResultType]::ParameterName, 'Select one or more available diagnostic checks')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--preview-fixes', '--preview-fixes', [CompletionResultType]::ParameterName, 'Preview registered host repair commands and their review digests without applying changes')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Auto-correct systems issues where possible')
            [CompletionResult]::new('--fix', '--fix', [CompletionResultType]::ParameterName, 'Auto-correct systems issues where possible')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Start interactive TUI to selectively apply fixes')
            [CompletionResult]::new('--interactive', '--interactive', [CompletionResultType]::ParameterName, 'Start interactive TUI to selectively apply fixes')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Choose to output a JSON issue report to stdout')
            [CompletionResult]::new('--report', '--report', [CompletionResultType]::ParameterName, 'Choose to output a JSON issue report to stdout')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;diff' {
            [CompletionResult]::new('--cutoff', '--cutoff', [CompletionResultType]::ParameterName, 'Positive numeric difference cutoff')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Comparison output format')
            [CompletionResult]::new('--length', '--length', [CompletionResultType]::ParameterName, 'Positive prefix or suffix scalar count')
            [CompletionResult]::new('--max-collection-items', '--max-collection-items', [CompletionResultType]::ParameterName, 'Maximum generated or supplied collection items')
            [CompletionResult]::new('--max-input-scalars', '--max-input-scalars', [CompletionResultType]::ParameterName, 'Maximum Unicode scalar values in either textual operand')
            [CompletionResult]::new('--max-work-units', '--max-work-units', [CompletionResultType]::ParameterName, 'Maximum charged comparison work units')
            [CompletionResult]::new('--method', '--method', [CompletionResultType]::ParameterName, 'Pairwise similarity method; switches from semantic diff mode')
            [CompletionResult]::new('--ngram-width', '--ngram-width', [CompletionResultType]::ParameterName, 'Use unpadded character n-grams instead of words for set methods')
            [CompletionResult]::new('--preprocess', '--preprocess', [CompletionResultType]::ParameterName, 'Text preprocessing; defaults to raw')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Metadata standard override')
            [CompletionResult]::new('--standard', '--standard', [CompletionResultType]::ParameterName, 'Metadata standard override')
            [CompletionResult]::new('--threshold', '--threshold', [CompletionResultType]::ParameterName, 'Token-match threshold from zero to one')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--values', '--values', [CompletionResultType]::ParameterName, 'Treat both operands as literal values instead of file paths')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;download' {
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Path to configuration file (JSON, JSONC, or YAML)')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to configuration file (JSON, JSONC, or YAML)')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) used to include files while downloading')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) to ignore while downloading')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) to ignore while downloading')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Path to output directory where the downloaded content should be saved')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Path to output directory where the downloaded content should be saved')
            [CompletionResult]::new('--archive-format', '--archive-format', [CompletionResultType]::ParameterName, 'Force archive handling and bypass content inference')
            [CompletionResult]::new('--netrc-file', '--netrc-file', [CompletionResultType]::ParameterName, 'Use exactly this netrc file for HTTPS BagIt archive downloads')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Save downloaded files directly beneath the output directory')
            [CompletionResult]::new('--flatten', '--flatten', [CompletionResultType]::ParameterName, 'Save downloaded files directly beneath the output directory')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Replace existing files or directories at selected output paths')
            [CompletionResult]::new('--clobber', '--clobber', [CompletionResultType]::ParameterName, 'Replace existing files or directories at selected output paths')
            [CompletionResult]::new('--netrc', '--netrc', [CompletionResultType]::ParameterName, 'Use the netrc file in your home directory for HTTPS BagIt archive downloads')
            [CompletionResult]::new('--strict', '--strict', [CompletionResultType]::ParameterName, 'Reject deprecated research activity fields during database ingestion')
            [CompletionResult]::new('--canonicalize', '--canonicalize', [CompletionResultType]::ParameterName, 'Rewrite deprecated research activity fields before database ingestion')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('chromium', 'chromium', [CompletionResultType]::ParameterValue, 'Install the pinned Chromium build used by PDF export')
            [CompletionResult]::new('model', 'model', [CompletionResultType]::ParameterValue, 'Download model weights for use with ACORN research harnesses and local inference')
            [CompletionResult]::new('needle', 'needle', [CompletionResultType]::ParameterValue, 'Download and verify the pinned Needle 3 engine, model, and license for this platform')
            [CompletionResult]::new('reviewed', 'reviewed', [CompletionResultType]::ParameterValue, 'Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer')
            [CompletionResult]::new('vale', 'vale', [CompletionResultType]::ParameterValue, 'Install the pinned Vale build used by prose analysis')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;fetch' {
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Path to configuration file (JSON, JSONC, or YAML)')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to configuration file (JSON, JSONC, or YAML)')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) used to include files while downloading')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) to ignore while downloading')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) to ignore while downloading')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Path to output directory where the downloaded content should be saved')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Path to output directory where the downloaded content should be saved')
            [CompletionResult]::new('--archive-format', '--archive-format', [CompletionResultType]::ParameterName, 'Force archive handling and bypass content inference')
            [CompletionResult]::new('--netrc-file', '--netrc-file', [CompletionResultType]::ParameterName, 'Use exactly this netrc file for HTTPS BagIt archive downloads')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Save downloaded files directly beneath the output directory')
            [CompletionResult]::new('--flatten', '--flatten', [CompletionResultType]::ParameterName, 'Save downloaded files directly beneath the output directory')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Replace existing files or directories at selected output paths')
            [CompletionResult]::new('--clobber', '--clobber', [CompletionResultType]::ParameterName, 'Replace existing files or directories at selected output paths')
            [CompletionResult]::new('--netrc', '--netrc', [CompletionResultType]::ParameterName, 'Use the netrc file in your home directory for HTTPS BagIt archive downloads')
            [CompletionResult]::new('--strict', '--strict', [CompletionResultType]::ParameterName, 'Reject deprecated research activity fields during database ingestion')
            [CompletionResult]::new('--canonicalize', '--canonicalize', [CompletionResultType]::ParameterName, 'Rewrite deprecated research activity fields before database ingestion')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('chromium', 'chromium', [CompletionResultType]::ParameterValue, 'Install the pinned Chromium build used by PDF export')
            [CompletionResult]::new('model', 'model', [CompletionResultType]::ParameterValue, 'Download model weights for use with ACORN research harnesses and local inference')
            [CompletionResult]::new('needle', 'needle', [CompletionResultType]::ParameterValue, 'Download and verify the pinned Needle 3 engine, model, and license for this platform')
            [CompletionResult]::new('reviewed', 'reviewed', [CompletionResultType]::ParameterValue, 'Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer')
            [CompletionResult]::new('vale', 'vale', [CompletionResultType]::ParameterValue, 'Install the pinned Vale build used by prose analysis')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;pull' {
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Path to configuration file (JSON, JSONC, or YAML)')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to configuration file (JSON, JSONC, or YAML)')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) used to include files while downloading')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) to ignore while downloading')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) to ignore while downloading')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Path to output directory where the downloaded content should be saved')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Path to output directory where the downloaded content should be saved')
            [CompletionResult]::new('--archive-format', '--archive-format', [CompletionResultType]::ParameterName, 'Force archive handling and bypass content inference')
            [CompletionResult]::new('--netrc-file', '--netrc-file', [CompletionResultType]::ParameterName, 'Use exactly this netrc file for HTTPS BagIt archive downloads')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Save downloaded files directly beneath the output directory')
            [CompletionResult]::new('--flatten', '--flatten', [CompletionResultType]::ParameterName, 'Save downloaded files directly beneath the output directory')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Replace existing files or directories at selected output paths')
            [CompletionResult]::new('--clobber', '--clobber', [CompletionResultType]::ParameterName, 'Replace existing files or directories at selected output paths')
            [CompletionResult]::new('--netrc', '--netrc', [CompletionResultType]::ParameterName, 'Use the netrc file in your home directory for HTTPS BagIt archive downloads')
            [CompletionResult]::new('--strict', '--strict', [CompletionResultType]::ParameterName, 'Reject deprecated research activity fields during database ingestion')
            [CompletionResult]::new('--canonicalize', '--canonicalize', [CompletionResultType]::ParameterName, 'Rewrite deprecated research activity fields before database ingestion')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('chromium', 'chromium', [CompletionResultType]::ParameterValue, 'Install the pinned Chromium build used by PDF export')
            [CompletionResult]::new('model', 'model', [CompletionResultType]::ParameterValue, 'Download model weights for use with ACORN research harnesses and local inference')
            [CompletionResult]::new('needle', 'needle', [CompletionResultType]::ParameterValue, 'Download and verify the pinned Needle 3 engine, model, and license for this platform')
            [CompletionResult]::new('reviewed', 'reviewed', [CompletionResultType]::ParameterValue, 'Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer')
            [CompletionResult]::new('vale', 'vale', [CompletionResultType]::ParameterValue, 'Install the pinned Vale build used by prose analysis')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;download;chromium' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;fetch;chromium' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;pull;chromium' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;download;model' {
            [CompletionResult]::new('--model-file', '--model-file', [CompletionResultType]::ParameterName, 'URI or local path to a model list file')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Path to an application configuration file listing models')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to an application configuration file listing models')
            [CompletionResult]::new('--search-limit', '--search-limit', [CompletionResultType]::ParameterName, 'Maximum number of Hugging Face repositories to search')
            [CompletionResult]::new('--minimum-popularity', '--minimum-popularity', [CompletionResultType]::ParameterName, 'Minimum downloads required for a GGUF fallback repository')
            [CompletionResult]::new('--sync', '--sync', [CompletionResultType]::ParameterName, 'Synchronize resolved models with configured inference applications')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) used to include model weight sources while downloading')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) to ignore model weight sources while downloading')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) to ignore model weight sources while downloading')
            [CompletionResult]::new('--quantization', '--quantization', [CompletionResultType]::ParameterName, 'Ordered, exact GGUF quantizations to consider')
            [CompletionResult]::new('--gpu-memory', '--gpu-memory', [CompletionResultType]::ParameterName, 'Maximum GPU memory available for model weights')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Local directory where downloaded model weights should be saved')
            [CompletionResult]::new('--local-dir', '--local-dir', [CompletionResultType]::ParameterName, 'Local directory where downloaded model weights should be saved')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Local directory where downloaded model weights should be saved')
            [CompletionResult]::new('--whitelist', '--whitelist', [CompletionResultType]::ParameterName, 'Only download models with these user-facing names')
            [CompletionResult]::new('--whitelist-file', '--whitelist-file', [CompletionResultType]::ParameterName, 'URI or local path to a model whitelist file')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format for --raw results')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--no-fallback', '--no-fallback', [CompletionResultType]::ParameterName, 'Disable automatic GGUF fallback repository discovery')
            [CompletionResult]::new('--interactive', '--interactive', [CompletionResultType]::ParameterName, 'Open an interactive picker when fallback finds multiple repositories')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Assume synchronized models exist under the models directory')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Preview resolution and synchronization without writes')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Preview resolution and synchronization without writes')
            [CompletionResult]::new('--copy', '--copy', [CompletionResultType]::ParameterName, 'Copy local model files into the model directory instead of referencing in place')
            [CompletionResult]::new('--symlink', '--symlink', [CompletionResultType]::ParameterName, 'Create symlinks to local model files in the model directory instead of referencing in place')
            [CompletionResult]::new('--skip-verify-checksum', '--skip-verify-checksum', [CompletionResultType]::ParameterName, 'Skip SHA-256 checksum verification when checksum sidecar metadata is available')
            [CompletionResult]::new('--raw', '--raw', [CompletionResultType]::ParameterName, 'Output structured JSON (or YAML with --format yaml) of resolved models')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;fetch;model' {
            [CompletionResult]::new('--model-file', '--model-file', [CompletionResultType]::ParameterName, 'URI or local path to a model list file')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Path to an application configuration file listing models')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to an application configuration file listing models')
            [CompletionResult]::new('--search-limit', '--search-limit', [CompletionResultType]::ParameterName, 'Maximum number of Hugging Face repositories to search')
            [CompletionResult]::new('--minimum-popularity', '--minimum-popularity', [CompletionResultType]::ParameterName, 'Minimum downloads required for a GGUF fallback repository')
            [CompletionResult]::new('--sync', '--sync', [CompletionResultType]::ParameterName, 'Synchronize resolved models with configured inference applications')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) used to include model weight sources while downloading')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) to ignore model weight sources while downloading')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) to ignore model weight sources while downloading')
            [CompletionResult]::new('--quantization', '--quantization', [CompletionResultType]::ParameterName, 'Ordered, exact GGUF quantizations to consider')
            [CompletionResult]::new('--gpu-memory', '--gpu-memory', [CompletionResultType]::ParameterName, 'Maximum GPU memory available for model weights')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Local directory where downloaded model weights should be saved')
            [CompletionResult]::new('--local-dir', '--local-dir', [CompletionResultType]::ParameterName, 'Local directory where downloaded model weights should be saved')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Local directory where downloaded model weights should be saved')
            [CompletionResult]::new('--whitelist', '--whitelist', [CompletionResultType]::ParameterName, 'Only download models with these user-facing names')
            [CompletionResult]::new('--whitelist-file', '--whitelist-file', [CompletionResultType]::ParameterName, 'URI or local path to a model whitelist file')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format for --raw results')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--no-fallback', '--no-fallback', [CompletionResultType]::ParameterName, 'Disable automatic GGUF fallback repository discovery')
            [CompletionResult]::new('--interactive', '--interactive', [CompletionResultType]::ParameterName, 'Open an interactive picker when fallback finds multiple repositories')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Assume synchronized models exist under the models directory')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Preview resolution and synchronization without writes')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Preview resolution and synchronization without writes')
            [CompletionResult]::new('--copy', '--copy', [CompletionResultType]::ParameterName, 'Copy local model files into the model directory instead of referencing in place')
            [CompletionResult]::new('--symlink', '--symlink', [CompletionResultType]::ParameterName, 'Create symlinks to local model files in the model directory instead of referencing in place')
            [CompletionResult]::new('--skip-verify-checksum', '--skip-verify-checksum', [CompletionResultType]::ParameterName, 'Skip SHA-256 checksum verification when checksum sidecar metadata is available')
            [CompletionResult]::new('--raw', '--raw', [CompletionResultType]::ParameterName, 'Output structured JSON (or YAML with --format yaml) of resolved models')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;pull;model' {
            [CompletionResult]::new('--model-file', '--model-file', [CompletionResultType]::ParameterName, 'URI or local path to a model list file')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Path to an application configuration file listing models')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to an application configuration file listing models')
            [CompletionResult]::new('--search-limit', '--search-limit', [CompletionResultType]::ParameterName, 'Maximum number of Hugging Face repositories to search')
            [CompletionResult]::new('--minimum-popularity', '--minimum-popularity', [CompletionResultType]::ParameterName, 'Minimum downloads required for a GGUF fallback repository')
            [CompletionResult]::new('--sync', '--sync', [CompletionResultType]::ParameterName, 'Synchronize resolved models with configured inference applications')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) used to include model weight sources while downloading')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) to ignore model weight sources while downloading')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) to ignore model weight sources while downloading')
            [CompletionResult]::new('--quantization', '--quantization', [CompletionResultType]::ParameterName, 'Ordered, exact GGUF quantizations to consider')
            [CompletionResult]::new('--gpu-memory', '--gpu-memory', [CompletionResultType]::ParameterName, 'Maximum GPU memory available for model weights')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Local directory where downloaded model weights should be saved')
            [CompletionResult]::new('--local-dir', '--local-dir', [CompletionResultType]::ParameterName, 'Local directory where downloaded model weights should be saved')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Local directory where downloaded model weights should be saved')
            [CompletionResult]::new('--whitelist', '--whitelist', [CompletionResultType]::ParameterName, 'Only download models with these user-facing names')
            [CompletionResult]::new('--whitelist-file', '--whitelist-file', [CompletionResultType]::ParameterName, 'URI or local path to a model whitelist file')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format for --raw results')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--no-fallback', '--no-fallback', [CompletionResultType]::ParameterName, 'Disable automatic GGUF fallback repository discovery')
            [CompletionResult]::new('--interactive', '--interactive', [CompletionResultType]::ParameterName, 'Open an interactive picker when fallback finds multiple repositories')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Assume synchronized models exist under the models directory')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Preview resolution and synchronization without writes')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Preview resolution and synchronization without writes')
            [CompletionResult]::new('--copy', '--copy', [CompletionResultType]::ParameterName, 'Copy local model files into the model directory instead of referencing in place')
            [CompletionResult]::new('--symlink', '--symlink', [CompletionResultType]::ParameterName, 'Create symlinks to local model files in the model directory instead of referencing in place')
            [CompletionResult]::new('--skip-verify-checksum', '--skip-verify-checksum', [CompletionResultType]::ParameterName, 'Skip SHA-256 checksum verification when checksum sidecar metadata is available')
            [CompletionResult]::new('--raw', '--raw', [CompletionResultType]::ParameterName, 'Output structured JSON (or YAML with --format yaml) of resolved models')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;download;needle' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;fetch;needle' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;pull;needle' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;download;reviewed' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Download an exact review into a new directory; emit verified file receipts')
            [CompletionResult]::new('plan', 'plan', [CompletionResultType]::ParameterValue, 'Read immutable file metadata and emit a review; no payload files are downloaded')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;download;reviewed;apply' {
            [CompletionResult]::new('--plan', '--plan', [CompletionResultType]::ParameterName, 'JSON plan returned by `download reviewed plan`')
            [CompletionResult]::new('--review', '--review', [CompletionResultType]::ParameterName, 'Exact SHA-256 shown in the reviewed plan')
            [CompletionResult]::new('--destination', '--destination', [CompletionResultType]::ParameterName, 'New destination directory; its parent must already exist')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--consent', '--consent', [CompletionResultType]::ParameterName, 'Confirm the complete file list, destination and license evidence')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;download;reviewed;plan' {
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Source JSON containing provider, origin, repository, revision and relative files')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;download;reviewed;help' {
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Download an exact review into a new directory; emit verified file receipts')
            [CompletionResult]::new('plan', 'plan', [CompletionResultType]::ParameterValue, 'Read immutable file metadata and emit a review; no payload files are downloaded')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;download;reviewed;help;apply' {
            break
        }
        'acorn;download;reviewed;help;plan' {
            break
        }
        'acorn;download;reviewed;help;help' {
            break
        }
        'acorn;fetch;reviewed' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Download an exact review into a new directory; emit verified file receipts')
            [CompletionResult]::new('plan', 'plan', [CompletionResultType]::ParameterValue, 'Read immutable file metadata and emit a review; no payload files are downloaded')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;fetch;reviewed;apply' {
            [CompletionResult]::new('--plan', '--plan', [CompletionResultType]::ParameterName, 'JSON plan returned by `download reviewed plan`')
            [CompletionResult]::new('--review', '--review', [CompletionResultType]::ParameterName, 'Exact SHA-256 shown in the reviewed plan')
            [CompletionResult]::new('--destination', '--destination', [CompletionResultType]::ParameterName, 'New destination directory; its parent must already exist')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--consent', '--consent', [CompletionResultType]::ParameterName, 'Confirm the complete file list, destination and license evidence')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;fetch;reviewed;plan' {
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Source JSON containing provider, origin, repository, revision and relative files')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;fetch;reviewed;help' {
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Download an exact review into a new directory; emit verified file receipts')
            [CompletionResult]::new('plan', 'plan', [CompletionResultType]::ParameterValue, 'Read immutable file metadata and emit a review; no payload files are downloaded')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;fetch;reviewed;help;apply' {
            break
        }
        'acorn;fetch;reviewed;help;plan' {
            break
        }
        'acorn;fetch;reviewed;help;help' {
            break
        }
        'acorn;pull;reviewed' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Download an exact review into a new directory; emit verified file receipts')
            [CompletionResult]::new('plan', 'plan', [CompletionResultType]::ParameterValue, 'Read immutable file metadata and emit a review; no payload files are downloaded')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;pull;reviewed;apply' {
            [CompletionResult]::new('--plan', '--plan', [CompletionResultType]::ParameterName, 'JSON plan returned by `download reviewed plan`')
            [CompletionResult]::new('--review', '--review', [CompletionResultType]::ParameterName, 'Exact SHA-256 shown in the reviewed plan')
            [CompletionResult]::new('--destination', '--destination', [CompletionResultType]::ParameterName, 'New destination directory; its parent must already exist')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--consent', '--consent', [CompletionResultType]::ParameterName, 'Confirm the complete file list, destination and license evidence')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;pull;reviewed;plan' {
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Source JSON containing provider, origin, repository, revision and relative files')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;pull;reviewed;help' {
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Download an exact review into a new directory; emit verified file receipts')
            [CompletionResult]::new('plan', 'plan', [CompletionResultType]::ParameterValue, 'Read immutable file metadata and emit a review; no payload files are downloaded')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;pull;reviewed;help;apply' {
            break
        }
        'acorn;pull;reviewed;help;plan' {
            break
        }
        'acorn;pull;reviewed;help;help' {
            break
        }
        'acorn;download;vale' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;fetch;vale' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;pull;vale' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;download;help' {
            [CompletionResult]::new('chromium', 'chromium', [CompletionResultType]::ParameterValue, 'Install the pinned Chromium build used by PDF export')
            [CompletionResult]::new('model', 'model', [CompletionResultType]::ParameterValue, 'Download model weights for use with ACORN research harnesses and local inference')
            [CompletionResult]::new('needle', 'needle', [CompletionResultType]::ParameterValue, 'Download and verify the pinned Needle 3 engine, model, and license for this platform')
            [CompletionResult]::new('reviewed', 'reviewed', [CompletionResultType]::ParameterValue, 'Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer')
            [CompletionResult]::new('vale', 'vale', [CompletionResultType]::ParameterValue, 'Install the pinned Vale build used by prose analysis')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;download;help;chromium' {
            break
        }
        'acorn;download;help;model' {
            break
        }
        'acorn;download;help;needle' {
            break
        }
        'acorn;download;help;reviewed' {
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Download an exact review into a new directory; emit verified file receipts')
            [CompletionResult]::new('plan', 'plan', [CompletionResultType]::ParameterValue, 'Read immutable file metadata and emit a review; no payload files are downloaded')
            break
        }
        'acorn;download;help;reviewed;apply' {
            break
        }
        'acorn;download;help;reviewed;plan' {
            break
        }
        'acorn;download;help;vale' {
            break
        }
        'acorn;download;help;help' {
            break
        }
        'acorn;fetch;help' {
            [CompletionResult]::new('chromium', 'chromium', [CompletionResultType]::ParameterValue, 'Install the pinned Chromium build used by PDF export')
            [CompletionResult]::new('model', 'model', [CompletionResultType]::ParameterValue, 'Download model weights for use with ACORN research harnesses and local inference')
            [CompletionResult]::new('needle', 'needle', [CompletionResultType]::ParameterValue, 'Download and verify the pinned Needle 3 engine, model, and license for this platform')
            [CompletionResult]::new('reviewed', 'reviewed', [CompletionResultType]::ParameterValue, 'Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer')
            [CompletionResult]::new('vale', 'vale', [CompletionResultType]::ParameterValue, 'Install the pinned Vale build used by prose analysis')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;fetch;help;chromium' {
            break
        }
        'acorn;fetch;help;model' {
            break
        }
        'acorn;fetch;help;needle' {
            break
        }
        'acorn;fetch;help;reviewed' {
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Download an exact review into a new directory; emit verified file receipts')
            [CompletionResult]::new('plan', 'plan', [CompletionResultType]::ParameterValue, 'Read immutable file metadata and emit a review; no payload files are downloaded')
            break
        }
        'acorn;fetch;help;reviewed;apply' {
            break
        }
        'acorn;fetch;help;reviewed;plan' {
            break
        }
        'acorn;fetch;help;vale' {
            break
        }
        'acorn;fetch;help;help' {
            break
        }
        'acorn;pull;help' {
            [CompletionResult]::new('chromium', 'chromium', [CompletionResultType]::ParameterValue, 'Install the pinned Chromium build used by PDF export')
            [CompletionResult]::new('model', 'model', [CompletionResultType]::ParameterValue, 'Download model weights for use with ACORN research harnesses and local inference')
            [CompletionResult]::new('needle', 'needle', [CompletionResultType]::ParameterValue, 'Download and verify the pinned Needle 3 engine, model, and license for this platform')
            [CompletionResult]::new('reviewed', 'reviewed', [CompletionResultType]::ParameterValue, 'Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer')
            [CompletionResult]::new('vale', 'vale', [CompletionResultType]::ParameterValue, 'Install the pinned Vale build used by prose analysis')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;pull;help;chromium' {
            break
        }
        'acorn;pull;help;model' {
            break
        }
        'acorn;pull;help;needle' {
            break
        }
        'acorn;pull;help;reviewed' {
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Download an exact review into a new directory; emit verified file receipts')
            [CompletionResult]::new('plan', 'plan', [CompletionResultType]::ParameterValue, 'Read immutable file metadata and emit a review; no payload files are downloaded')
            break
        }
        'acorn;pull;help;reviewed;apply' {
            break
        }
        'acorn;pull;help;reviewed;plan' {
            break
        }
        'acorn;pull;help;vale' {
            break
        }
        'acorn;pull;help;help' {
            break
        }
        'acorn;export' {
            [CompletionResult]::new('-b', '-b', [CompletionResultType]::ParameterName, 'Export files that were changed in a given Git branch')
            [CompletionResult]::new('--branch', '--branch', [CompletionResultType]::ParameterName, 'Export files that were changed in a given Git branch')
            [CompletionResult]::new('--chrome-path', '--chrome-path', [CompletionResultType]::ParameterName, 'Chrome or Chromium executable to use for PDF export and for the diagrams in RevealJS presentations')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Export files that were changed in a given Git commit')
            [CompletionResult]::new('--commit', '--commit', [CompletionResultType]::ParameterName, 'Export files that were changed in a given Git commit')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to application configuration containing crosswalk import defaults')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Export target file format')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Export target file format')
            [CompletionResult]::new('--archive-format', '--archive-format', [CompletionResultType]::ParameterName, 'BagIt archive container format')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) applied to absolute paths of files to include during export')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) applied to absolute paths of files to exclude from export process')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regular expression pattern(s) applied to absolute paths of files to exclude from export process')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Path to output directory where the export artifacts should be saved')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Path to output directory where the export artifacts should be saved')
            [CompletionResult]::new('--template', '--template', [CompletionResultType]::ParameterName, 'Slide template for RevealJS presentations (default: chosen from the source)')
            [CompletionResult]::new('--theme', '--theme', [CompletionResultType]::ParameterName, 'Theme for RevealJS presentations: acorn-dark, acorn-light, ornl or uswds (default: chosen by the template)')
            [CompletionResult]::new('--plugins', '--plugins', [CompletionResultType]::ParameterName, 'Built-in plugins a RevealJS presentation may use, separated by commas: menu, simplemenu, verticator, search, pointer, zoom, copycode, glossary, references, sequence, tablechart, math, highlight, markdown (default: all but simplemenu, each only when the slides need it)')
            [CompletionResult]::new('--plugin-file', '--plugin-file', [CompletionResultType]::ParameterName, 'Add a third-party plugin to RevealJS presentations; repeat for each .js, .css or .json settings file')
            [CompletionResult]::new('-S', '-S ', [CompletionResultType]::ParameterName, 'Skip one or more available export check categories')
            [CompletionResult]::new('--skip', '--skip', [CompletionResultType]::ParameterName, 'Skip one or more available export check categories')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Path to reference file to be used when exporting to PowerPoint')
            [CompletionResult]::new('--reference', '--reference', [CompletionResultType]::ParameterName, 'Path to reference file to be used when exporting to PowerPoint')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('--standard', '--standard', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('--target', '--target', [CompletionResultType]::ParameterName, 'Artifact target to export')
            [CompletionResult]::new('--since', '--since', [CompletionResultType]::ParameterName, 'Inclusive RFC 3339 timestamp for updates exports')
            [CompletionResult]::new('--from', '--from', [CompletionResultType]::ParameterName, 'Metadata standard to use for source data inference (default: auto-detect)')
            [CompletionResult]::new('--crosswalk-contact', '--crosswalk-contact', [CompletionResultType]::ParameterName, 'JSON or YAML contact required for Dublin Core or RAiD import; overrides options.crosswalk.contact')
            [CompletionResult]::new('--local-identifier', '--local-identifier', [CompletionResultType]::ParameterName, 'Local RAD import identifier; overrides options.crosswalk.localIdentifier')
            [CompletionResult]::new('--to', '--to', [CompletionResultType]::ParameterName, 'Target metadata standard for crosswalk conversion')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--browser-storage', '--browser-storage', [CompletionResultType]::ParameterName, 'With --schema, print the schema of what the browser workspace keeps in local storage instead of a metadata standard')
            [CompletionResult]::new('--combine', '--combine', [CompletionResultType]::ParameterName, 'Combine all export artifacts into a single artifact')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Run export without making changes. Will print what would happen')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Run export without making changes. Will print what would happen')
            [CompletionResult]::new('--full-timestamp', '--full-timestamp', [CompletionResultType]::ParameterName, 'Show the full date and time in updates PDFs instead of month and day')
            [CompletionResult]::new('--show-aspect-labels', '--show-aspect-labels', [CompletionResultType]::ParameterName, 'Show ASPECT attribute labels in exported charts')
            [CompletionResult]::new('--show-aspect-scores', '--show-aspect-scores', [CompletionResultType]::ParameterName, 'Show ASPECT numeric scores in exported charts')
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Export files that were changed in a given merge request (Gitlab) or pull request (GitHub)')
            [CompletionResult]::new('--merge-request', '--merge-request', [CompletionResultType]::ParameterName, 'Export files that were changed in a given merge request (Gitlab) or pull request (GitHub)')
            [CompletionResult]::new('--schema', '--schema', [CompletionResultType]::ParameterName, 'Print JSON or YAML schema for the selected standard to stdout')
            [CompletionResult]::new('--tools', '--tools', [CompletionResultType]::ParameterName, 'Export the canonical Needle-compatible ACORN tool catalog as tools.json')
            [CompletionResult]::new('--no-notes', '--no-notes', [CompletionResultType]::ParameterName, 'Leave speaker notes and source paths out of RevealJS presentations; anyone with the file can read them otherwise')
            [CompletionResult]::new('--no-plugins', '--no-plugins', [CompletionResultType]::ParameterName, 'Leave every built-in plugin out of RevealJS presentations')
            [CompletionResult]::new('--raw', '--raw', [CompletionResultType]::ParameterName, 'Suppress output from external commands while preserving ACORN output — useful for piping')
            [CompletionResult]::new('--strict', '--strict', [CompletionResultType]::ParameterName, 'Fail if conversion loses data (only for crosswalk exports)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;infer' {
            [CompletionResult]::new('-b', '-b', [CompletionResultType]::ParameterName, 'Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`')
            [CompletionResult]::new('--backend', '--backend', [CompletionResultType]::ParameterName, 'Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`')
            [CompletionResult]::new('-a', '-a', [CompletionResultType]::ParameterName, 'ACP agent identifier; defaults to `opencode`')
            [CompletionResult]::new('--agent', '--agent', [CompletionResultType]::ParameterName, 'ACP agent identifier; defaults to `opencode`')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Explicit ACP agent executable')
            [CompletionResult]::new('--agent-executable', '--agent-executable', [CompletionResultType]::ParameterName, 'Explicit ACP agent executable')
            [CompletionResult]::new('-W', '-W ', [CompletionResultType]::ParameterName, 'ACP session working directory')
            [CompletionResult]::new('--working-directory', '--working-directory', [CompletionResultType]::ParameterName, 'ACP session working directory')
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Model selector; required for OpenAI-compatible inference')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Model selector; required for OpenAI-compatible inference')
            [CompletionResult]::new('-u', '-u', [CompletionResultType]::ParameterName, 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`')
            [CompletionResult]::new('--base-url', '--base-url', [CompletionResultType]::ParameterName, 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`')
            [CompletionResult]::new('-e', '-e', [CompletionResultType]::ParameterName, 'OpenAI-compatible endpoint shape')
            [CompletionResult]::new('--endpoint-mode', '--endpoint-mode', [CompletionResultType]::ParameterName, 'OpenAI-compatible endpoint shape')
            [CompletionResult]::new('-T', '-T ', [CompletionResultType]::ParameterName, 'Maximum inference duration')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Maximum inference duration')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Select one capability ID; required to run a routed handler')
            [CompletionResult]::new('--capability', '--capability', [CompletionResultType]::ParameterName, 'Select one capability ID; required to run a routed handler')
            [CompletionResult]::new('-j', '-j', [CompletionResultType]::ParameterName, 'Exact caller-supplied JSON object; required to run a routed handler')
            [CompletionResult]::new('--input-json', '--input-json', [CompletionResultType]::ParameterName, 'Exact caller-supplied JSON object; required to run a routed handler')
            [CompletionResult]::new('-B', '-B ', [CompletionResultType]::ParameterName, 'Explicit configured executor binding ID')
            [CompletionResult]::new('--binding', '--binding', [CompletionResultType]::ParameterName, 'Explicit configured executor binding ID')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Exact output destination for an authorized apply operation')
            [CompletionResult]::new('--destination', '--destination', [CompletionResultType]::ParameterName, 'Exact output destination for an authorized apply operation')
            [CompletionResult]::new('-L', '-L ', [CompletionResultType]::ParameterName, 'ModelKit directory, file:// URI, HTTP(S) manifest URI, or digest-pinned oci:// reference')
            [CompletionResult]::new('--custom-location', '--custom-location', [CompletionResultType]::ParameterName, 'ModelKit directory, file:// URI, HTTP(S) manifest URI, or digest-pinned oci:// reference')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Minimum calibrated confidence required before executing a tool (default: 0.8)')
            [CompletionResult]::new('--threshold', '--threshold', [CompletionResultType]::ParameterName, 'Minimum calibrated confidence required before executing a tool (default: 0.8)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Maximum number of Needle tool-selection rounds (default: 8)')
            [CompletionResult]::new('--max-rounds', '--max-rounds', [CompletionResultType]::ParameterName, 'Maximum number of Needle tool-selection rounds (default: 8)')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Keep a grounded, persistent conversation in the current terminal')
            [CompletionResult]::new('--interactive', '--interactive', [CompletionResultType]::ParameterName, 'Keep a grounded, persistent conversation in the current terminal')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Select one terminal native capability; unscoped requests preview only')
            [CompletionResult]::new('--route', '--route', [CompletionResultType]::ParameterName, 'Select one terminal native capability; unscoped requests preview only')
            [CompletionResult]::new('-R', '-R ', [CompletionResultType]::ParameterName, 'Preview a route without invoking its handler (implied when unscoped)')
            [CompletionResult]::new('--route-preview', '--route-preview', [CompletionResultType]::ParameterName, 'Preview a route without invoking its handler (implied when unscoped)')
            [CompletionResult]::new('-A', '-A ', [CompletionResultType]::ParameterName, 'Grant one exact mutating operation using the supplied capability, binding, arguments, and destination')
            [CompletionResult]::new('--apply', '--apply', [CompletionResultType]::ParameterName, 'Grant one exact mutating operation using the supplied capability, binding, arguments, and destination')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Hydrate and run an embedded prompt or local Rhai script')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;ask' {
            [CompletionResult]::new('-b', '-b', [CompletionResultType]::ParameterName, 'Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`')
            [CompletionResult]::new('--backend', '--backend', [CompletionResultType]::ParameterName, 'Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`')
            [CompletionResult]::new('-a', '-a', [CompletionResultType]::ParameterName, 'ACP agent identifier; defaults to `opencode`')
            [CompletionResult]::new('--agent', '--agent', [CompletionResultType]::ParameterName, 'ACP agent identifier; defaults to `opencode`')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Explicit ACP agent executable')
            [CompletionResult]::new('--agent-executable', '--agent-executable', [CompletionResultType]::ParameterName, 'Explicit ACP agent executable')
            [CompletionResult]::new('-W', '-W ', [CompletionResultType]::ParameterName, 'ACP session working directory')
            [CompletionResult]::new('--working-directory', '--working-directory', [CompletionResultType]::ParameterName, 'ACP session working directory')
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Model selector; required for OpenAI-compatible inference')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Model selector; required for OpenAI-compatible inference')
            [CompletionResult]::new('-u', '-u', [CompletionResultType]::ParameterName, 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`')
            [CompletionResult]::new('--base-url', '--base-url', [CompletionResultType]::ParameterName, 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`')
            [CompletionResult]::new('-e', '-e', [CompletionResultType]::ParameterName, 'OpenAI-compatible endpoint shape')
            [CompletionResult]::new('--endpoint-mode', '--endpoint-mode', [CompletionResultType]::ParameterName, 'OpenAI-compatible endpoint shape')
            [CompletionResult]::new('-T', '-T ', [CompletionResultType]::ParameterName, 'Maximum inference duration')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Maximum inference duration')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Select one capability ID; required to run a routed handler')
            [CompletionResult]::new('--capability', '--capability', [CompletionResultType]::ParameterName, 'Select one capability ID; required to run a routed handler')
            [CompletionResult]::new('-j', '-j', [CompletionResultType]::ParameterName, 'Exact caller-supplied JSON object; required to run a routed handler')
            [CompletionResult]::new('--input-json', '--input-json', [CompletionResultType]::ParameterName, 'Exact caller-supplied JSON object; required to run a routed handler')
            [CompletionResult]::new('-B', '-B ', [CompletionResultType]::ParameterName, 'Explicit configured executor binding ID')
            [CompletionResult]::new('--binding', '--binding', [CompletionResultType]::ParameterName, 'Explicit configured executor binding ID')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Exact output destination for an authorized apply operation')
            [CompletionResult]::new('--destination', '--destination', [CompletionResultType]::ParameterName, 'Exact output destination for an authorized apply operation')
            [CompletionResult]::new('-L', '-L ', [CompletionResultType]::ParameterName, 'ModelKit directory, file:// URI, HTTP(S) manifest URI, or digest-pinned oci:// reference')
            [CompletionResult]::new('--custom-location', '--custom-location', [CompletionResultType]::ParameterName, 'ModelKit directory, file:// URI, HTTP(S) manifest URI, or digest-pinned oci:// reference')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Minimum calibrated confidence required before executing a tool (default: 0.8)')
            [CompletionResult]::new('--threshold', '--threshold', [CompletionResultType]::ParameterName, 'Minimum calibrated confidence required before executing a tool (default: 0.8)')
            [CompletionResult]::new('-n', '-n', [CompletionResultType]::ParameterName, 'Maximum number of Needle tool-selection rounds (default: 8)')
            [CompletionResult]::new('--max-rounds', '--max-rounds', [CompletionResultType]::ParameterName, 'Maximum number of Needle tool-selection rounds (default: 8)')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Keep a grounded, persistent conversation in the current terminal')
            [CompletionResult]::new('--interactive', '--interactive', [CompletionResultType]::ParameterName, 'Keep a grounded, persistent conversation in the current terminal')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Select one terminal native capability; unscoped requests preview only')
            [CompletionResult]::new('--route', '--route', [CompletionResultType]::ParameterName, 'Select one terminal native capability; unscoped requests preview only')
            [CompletionResult]::new('-R', '-R ', [CompletionResultType]::ParameterName, 'Preview a route without invoking its handler (implied when unscoped)')
            [CompletionResult]::new('--route-preview', '--route-preview', [CompletionResultType]::ParameterName, 'Preview a route without invoking its handler (implied when unscoped)')
            [CompletionResult]::new('-A', '-A ', [CompletionResultType]::ParameterName, 'Grant one exact mutating operation using the supplied capability, binding, arguments, and destination')
            [CompletionResult]::new('--apply', '--apply', [CompletionResultType]::ParameterName, 'Grant one exact mutating operation using the supplied capability, binding, arguments, and destination')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Hydrate and run an embedded prompt or local Rhai script')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;infer;run' {
            [CompletionResult]::new('--data', '--data', [CompletionResultType]::ParameterName, 'JSON object; omit the value to read standard input or use `--paste`')
            [CompletionResult]::new('--set', '--set', [CompletionResultType]::ParameterName, 'Override one top-level scalar prompt-data value')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Serialization format for the prompt input-data block')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Command output format')
            [CompletionResult]::new('--backend', '--backend', [CompletionResultType]::ParameterName, 'Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`')
            [CompletionResult]::new('--agent', '--agent', [CompletionResultType]::ParameterName, 'ACP agent identifier; defaults to `opencode`')
            [CompletionResult]::new('--agent-executable', '--agent-executable', [CompletionResultType]::ParameterName, 'Explicit ACP agent executable')
            [CompletionResult]::new('--working-directory', '--working-directory', [CompletionResultType]::ParameterName, 'ACP session working directory')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Model selector; required for OpenAI-compatible inference')
            [CompletionResult]::new('--base-url', '--base-url', [CompletionResultType]::ParameterName, 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`')
            [CompletionResult]::new('--endpoint-mode', '--endpoint-mode', [CompletionResultType]::ParameterName, 'OpenAI-compatible endpoint shape')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Maximum inference duration')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Preview the fully hydrated prompt without starting an inference backend')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Preview the fully hydrated prompt without starting an inference backend')
            [CompletionResult]::new('--paste', '--paste', [CompletionResultType]::ParameterName, 'Read bare `--data` from the system clipboard')
            [CompletionResult]::new('--no-tools', '--no-tools', [CompletionResultType]::ParameterName, 'Run the ACP agent without its own tools, in an empty temporary folder')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;ask;run' {
            [CompletionResult]::new('--data', '--data', [CompletionResultType]::ParameterName, 'JSON object; omit the value to read standard input or use `--paste`')
            [CompletionResult]::new('--set', '--set', [CompletionResultType]::ParameterName, 'Override one top-level scalar prompt-data value')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Serialization format for the prompt input-data block')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Command output format')
            [CompletionResult]::new('--backend', '--backend', [CompletionResultType]::ParameterName, 'Inference backend; CLI overrides `ACORN_INFERENCE_BACKEND`, then defaults to `acp`')
            [CompletionResult]::new('--agent', '--agent', [CompletionResultType]::ParameterName, 'ACP agent identifier; defaults to `opencode`')
            [CompletionResult]::new('--agent-executable', '--agent-executable', [CompletionResultType]::ParameterName, 'Explicit ACP agent executable')
            [CompletionResult]::new('--working-directory', '--working-directory', [CompletionResultType]::ParameterName, 'ACP session working directory')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Model selector; required for OpenAI-compatible inference')
            [CompletionResult]::new('--base-url', '--base-url', [CompletionResultType]::ParameterName, 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`')
            [CompletionResult]::new('--endpoint-mode', '--endpoint-mode', [CompletionResultType]::ParameterName, 'OpenAI-compatible endpoint shape')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Maximum inference duration')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Preview the fully hydrated prompt without starting an inference backend')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Preview the fully hydrated prompt without starting an inference backend')
            [CompletionResult]::new('--paste', '--paste', [CompletionResultType]::ParameterName, 'Read bare `--data` from the system clipboard')
            [CompletionResult]::new('--no-tools', '--no-tools', [CompletionResultType]::ParameterName, 'Run the ACP agent without its own tools, in an empty temporary folder')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;infer;help' {
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Hydrate and run an embedded prompt or local Rhai script')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;infer;help;run' {
            break
        }
        'acorn;infer;help;help' {
            break
        }
        'acorn;ask;help' {
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Hydrate and run an embedded prompt or local Rhai script')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;ask;help;run' {
            break
        }
        'acorn;ask;help;help' {
            break
        }
        'acorn;format' {
            [CompletionResult]::new('-b', '-b', [CompletionResultType]::ParameterName, 'Format files that were changed in a given Git branch')
            [CompletionResult]::new('--branch', '--branch', [CompletionResultType]::ParameterName, 'Format files that were changed in a given Git branch')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Format files that were changed in a given Git commit')
            [CompletionResult]::new('--commit', '--commit', [CompletionResultType]::ParameterName, 'Format files that were changed in a given Git commit')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to application configuration containing Rhai quality gates')
            [CompletionResult]::new('--provider', '--provider', [CompletionResultType]::ParameterName, 'Enrichment provider(s); may be repeated or comma-delimited')
            [CompletionResult]::new('--report', '--report', [CompletionResultType]::ParameterName, 'Write what enrichment found to a JSON file. An existing file is replaced')
            [CompletionResult]::new('--evidence', '--evidence', [CompletionResultType]::ParameterName, 'Document that a model may use as its only source for empty fields: text, Markdown, HTML, PDF or an office file. HTML is sent with its tags')
            [CompletionResult]::new('--inference', '--inference', [CompletionResultType]::ParameterName, 'Ask a model to propose text for fields that are still empty after enrichment. Works on one file at a time')
            [CompletionResult]::new('--agent', '--agent', [CompletionResultType]::ParameterName, 'Coding agent used with `--inference acp` [default: opencode]')
            [CompletionResult]::new('--agent-executable', '--agent-executable', [CompletionResultType]::ParameterName, 'Path or command name of the agent''s ACP program')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Model used with `--inference`. An agent uses its own default model unless you name one')
            [CompletionResult]::new('--base-url', '--base-url', [CompletionResultType]::ParameterName, 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`')
            [CompletionResult]::new('--endpoint-mode', '--endpoint-mode', [CompletionResultType]::ParameterName, 'OpenAI-compatible endpoint shape')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Maximum time for each model request, up to 10 minutes')
            [CompletionResult]::new('--fuzzy', '--fuzzy', [CompletionResultType]::ParameterName, 'Controlled-vocabulary fuzzy matching profile')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regex pattern applied to absolute paths of files to include in formatting process')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regex pattern applied to absolute paths of files that determines whether they should be included in formatting process')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regex pattern applied to absolute paths of files that determines whether they should be included in formatting process')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('--standard', '--standard', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Run format without making changes to target file(s). Will print a diff of changes')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Run format without making changes to target file(s). Will print a diff of changes')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Run format without making changes to target file(s). Will print a diff of changes')
            [CompletionResult]::new('--enrich', '--enrich', [CompletionResultType]::ParameterName, 'Fill missing metadata from public services after formatting, and show what was found')
            [CompletionResult]::new('--interactive', '--interactive', [CompletionResultType]::ParameterName, 'Review uncertain formatting decisions in an inline terminal session')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color in dry-run output')
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Format files that were changed in a given merge request (Gitlab) or pull request (GitHub)')
            [CompletionResult]::new('--merge-request', '--merge-request', [CompletionResultType]::ParameterName, 'Format files that were changed in a given merge request (Gitlab) or pull request (GitHub)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;fmt' {
            [CompletionResult]::new('-b', '-b', [CompletionResultType]::ParameterName, 'Format files that were changed in a given Git branch')
            [CompletionResult]::new('--branch', '--branch', [CompletionResultType]::ParameterName, 'Format files that were changed in a given Git branch')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Format files that were changed in a given Git commit')
            [CompletionResult]::new('--commit', '--commit', [CompletionResultType]::ParameterName, 'Format files that were changed in a given Git commit')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to application configuration containing Rhai quality gates')
            [CompletionResult]::new('--provider', '--provider', [CompletionResultType]::ParameterName, 'Enrichment provider(s); may be repeated or comma-delimited')
            [CompletionResult]::new('--report', '--report', [CompletionResultType]::ParameterName, 'Write what enrichment found to a JSON file. An existing file is replaced')
            [CompletionResult]::new('--evidence', '--evidence', [CompletionResultType]::ParameterName, 'Document that a model may use as its only source for empty fields: text, Markdown, HTML, PDF or an office file. HTML is sent with its tags')
            [CompletionResult]::new('--inference', '--inference', [CompletionResultType]::ParameterName, 'Ask a model to propose text for fields that are still empty after enrichment. Works on one file at a time')
            [CompletionResult]::new('--agent', '--agent', [CompletionResultType]::ParameterName, 'Coding agent used with `--inference acp` [default: opencode]')
            [CompletionResult]::new('--agent-executable', '--agent-executable', [CompletionResultType]::ParameterName, 'Path or command name of the agent''s ACP program')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Model used with `--inference`. An agent uses its own default model unless you name one')
            [CompletionResult]::new('--base-url', '--base-url', [CompletionResultType]::ParameterName, 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`')
            [CompletionResult]::new('--endpoint-mode', '--endpoint-mode', [CompletionResultType]::ParameterName, 'OpenAI-compatible endpoint shape')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Maximum time for each model request, up to 10 minutes')
            [CompletionResult]::new('--fuzzy', '--fuzzy', [CompletionResultType]::ParameterName, 'Controlled-vocabulary fuzzy matching profile')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regex pattern applied to absolute paths of files to include in formatting process')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regex pattern applied to absolute paths of files that determines whether they should be included in formatting process')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regex pattern applied to absolute paths of files that determines whether they should be included in formatting process')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('--standard', '--standard', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Run format without making changes to target file(s). Will print a diff of changes')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Run format without making changes to target file(s). Will print a diff of changes')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Run format without making changes to target file(s). Will print a diff of changes')
            [CompletionResult]::new('--enrich', '--enrich', [CompletionResultType]::ParameterName, 'Fill missing metadata from public services after formatting, and show what was found')
            [CompletionResult]::new('--interactive', '--interactive', [CompletionResultType]::ParameterName, 'Review uncertain formatting decisions in an inline terminal session')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color in dry-run output')
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Format files that were changed in a given merge request (Gitlab) or pull request (GitHub)')
            [CompletionResult]::new('--merge-request', '--merge-request', [CompletionResultType]::ParameterName, 'Format files that were changed in a given merge request (Gitlab) or pull request (GitHub)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;gather' {
            [CompletionResult]::new('--fuzzy', '--fuzzy', [CompletionResultType]::ParameterName, 'Controlled-vocabulary fuzzy matching profile')
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Set the interval used by watch polling')
            [CompletionResult]::new('--poll-interval', '--poll-interval', [CompletionResultType]::ParameterName, 'Set the interval used by watch polling')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regex pattern applied to absolute paths of files to include in processing')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regex pattern applied to absolute paths of files that determines whether they should be included in processing')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regex pattern applied to absolute paths of files that determines whether they should be included in processing')
            [CompletionResult]::new('--max-depth', '--max-depth', [CompletionResultType]::ParameterName, 'Maximum directory descendant depth to search; direct children have depth 1')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Write the report to a file instead of stdout')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Write the report to a file instead of stdout')
            [CompletionResult]::new('--osti', '--osti', [CompletionResultType]::ParameterName, 'Search DOE CODE and return projects, people, or organizations')
            [CompletionResult]::new('--organization', '--organization', [CompletionResultType]::ParameterName, 'Restrict remote results to a credited organization')
            [CompletionResult]::new('--organization-role', '--organization-role', [CompletionResultType]::ParameterName, 'Organization relationship to match')
            [CompletionResult]::new('--lab', '--lab', [CompletionResultType]::ParameterName, 'Restrict results to a DOE laboratory and add its known ROR to persisted project candidates')
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Number of upstream projects requested per page')
            [CompletionResult]::new('--offset', '--offset', [CompletionResultType]::ParameterName, 'Zero-based upstream project offset')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Structured report format; defaults to console for terminals and JSON for pipes or files')
            [CompletionResult]::new('--report', '--report', [CompletionResultType]::ParameterName, 'Write what enrichment found to a JSON file. An existing file is replaced')
            [CompletionResult]::new('--evidence', '--evidence', [CompletionResultType]::ParameterName, 'Document that a model may use as its only source for empty fields: text, Markdown, HTML, PDF or an office file. HTML is sent with its tags')
            [CompletionResult]::new('--citation-format', '--citation-format', [CompletionResultType]::ParameterName, 'Citation format used for resolved DOI lines')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('--standard', '--standard', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('--text', '--text', [CompletionResultType]::ParameterName, 'Literal text to inspect; may be repeated')
            [CompletionResult]::new('--selector', '--selector', [CompletionResultType]::ParameterName, 'Map one field to a CSS selector; may be repeated for different fields')
            [CompletionResult]::new('--attribute', '--attribute', [CompletionResultType]::ParameterName, 'Read an HTML attribute instead of the text of a selected field')
            [CompletionResult]::new('--require', '--require', [CompletionResultType]::ParameterName, 'Fail when a selected field has no value; may be repeated')
            [CompletionResult]::new('--inference', '--inference', [CompletionResultType]::ParameterName, 'Ask a model to propose values for fields that are still empty')
            [CompletionResult]::new('--agent', '--agent', [CompletionResultType]::ParameterName, 'Coding agent used with `--inference acp` [default: opencode]')
            [CompletionResult]::new('--agent-executable', '--agent-executable', [CompletionResultType]::ParameterName, 'Path or command name of the agent''s ACP program')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Model used with `--inference`. An agent uses its own default model unless you name one')
            [CompletionResult]::new('--base-url', '--base-url', [CompletionResultType]::ParameterName, 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`')
            [CompletionResult]::new('--endpoint-mode', '--endpoint-mode', [CompletionResultType]::ParameterName, 'OpenAI-compatible endpoint shape')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Maximum time for each model request, up to 10 minutes')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--drafts', '--drafts', [CompletionResultType]::ParameterName, 'Preview partial project drafts as JSON without database persistence')
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Process files that were changed in a given merge request (GitLab) or pull request (GitHub)')
            [CompletionResult]::new('--merge-request', '--merge-request', [CompletionResultType]::ParameterName, 'Process files that were changed in a given merge request (GitLab) or pull request (GitHub)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Retrieve every matching upstream project page')
            [CompletionResult]::new('--raw', '--raw', [CompletionResultType]::ParameterName, 'Print identifiers as plain text, or enriched RAD candidates as JSON lines with `--enrich`')
            [CompletionResult]::new('--enrich', '--enrich', [CompletionResultType]::ParameterName, 'Fill missing metadata of gathered research activities from public services, and show what was found')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Use compact check output and suppress the discovery table')
            [CompletionResult]::new('--terse', '--terse', [CompletionResultType]::ParameterName, 'Use compact check output and suppress the discovery table')
            [CompletionResult]::new('--resolve', '--resolve', [CompletionResultType]::ParameterName, 'Resolve supported identifiers through their metadata providers')
            [CompletionResult]::new('--scrape', '--scrape', [CompletionResultType]::ParameterName, 'Extract research activity fields from HTML pages with explicit CSS selectors')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;harvest' {
            [CompletionResult]::new('--fuzzy', '--fuzzy', [CompletionResultType]::ParameterName, 'Controlled-vocabulary fuzzy matching profile')
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Set the interval used by watch polling')
            [CompletionResult]::new('--poll-interval', '--poll-interval', [CompletionResultType]::ParameterName, 'Set the interval used by watch polling')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regex pattern applied to absolute paths of files to include in processing')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regex pattern applied to absolute paths of files that determines whether they should be included in processing')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regex pattern applied to absolute paths of files that determines whether they should be included in processing')
            [CompletionResult]::new('--max-depth', '--max-depth', [CompletionResultType]::ParameterName, 'Maximum directory descendant depth to search; direct children have depth 1')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Write the report to a file instead of stdout')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Write the report to a file instead of stdout')
            [CompletionResult]::new('--osti', '--osti', [CompletionResultType]::ParameterName, 'Search DOE CODE and return projects, people, or organizations')
            [CompletionResult]::new('--organization', '--organization', [CompletionResultType]::ParameterName, 'Restrict remote results to a credited organization')
            [CompletionResult]::new('--organization-role', '--organization-role', [CompletionResultType]::ParameterName, 'Organization relationship to match')
            [CompletionResult]::new('--lab', '--lab', [CompletionResultType]::ParameterName, 'Restrict results to a DOE laboratory and add its known ROR to persisted project candidates')
            [CompletionResult]::new('--limit', '--limit', [CompletionResultType]::ParameterName, 'Number of upstream projects requested per page')
            [CompletionResult]::new('--offset', '--offset', [CompletionResultType]::ParameterName, 'Zero-based upstream project offset')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Structured report format; defaults to console for terminals and JSON for pipes or files')
            [CompletionResult]::new('--report', '--report', [CompletionResultType]::ParameterName, 'Write what enrichment found to a JSON file. An existing file is replaced')
            [CompletionResult]::new('--evidence', '--evidence', [CompletionResultType]::ParameterName, 'Document that a model may use as its only source for empty fields: text, Markdown, HTML, PDF or an office file. HTML is sent with its tags')
            [CompletionResult]::new('--citation-format', '--citation-format', [CompletionResultType]::ParameterName, 'Citation format used for resolved DOI lines')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('--standard', '--standard', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('--text', '--text', [CompletionResultType]::ParameterName, 'Literal text to inspect; may be repeated')
            [CompletionResult]::new('--selector', '--selector', [CompletionResultType]::ParameterName, 'Map one field to a CSS selector; may be repeated for different fields')
            [CompletionResult]::new('--attribute', '--attribute', [CompletionResultType]::ParameterName, 'Read an HTML attribute instead of the text of a selected field')
            [CompletionResult]::new('--require', '--require', [CompletionResultType]::ParameterName, 'Fail when a selected field has no value; may be repeated')
            [CompletionResult]::new('--inference', '--inference', [CompletionResultType]::ParameterName, 'Ask a model to propose values for fields that are still empty')
            [CompletionResult]::new('--agent', '--agent', [CompletionResultType]::ParameterName, 'Coding agent used with `--inference acp` [default: opencode]')
            [CompletionResult]::new('--agent-executable', '--agent-executable', [CompletionResultType]::ParameterName, 'Path or command name of the agent''s ACP program')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Model used with `--inference`. An agent uses its own default model unless you name one')
            [CompletionResult]::new('--base-url', '--base-url', [CompletionResultType]::ParameterName, 'OpenAI-compatible base URL; overrides `OPENAI_SERVER_HOST`')
            [CompletionResult]::new('--endpoint-mode', '--endpoint-mode', [CompletionResultType]::ParameterName, 'OpenAI-compatible endpoint shape')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Maximum time for each model request, up to 10 minutes')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--drafts', '--drafts', [CompletionResultType]::ParameterName, 'Preview partial project drafts as JSON without database persistence')
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Process files that were changed in a given merge request (GitLab) or pull request (GitHub)')
            [CompletionResult]::new('--merge-request', '--merge-request', [CompletionResultType]::ParameterName, 'Process files that were changed in a given merge request (GitLab) or pull request (GitHub)')
            [CompletionResult]::new('--all', '--all', [CompletionResultType]::ParameterName, 'Retrieve every matching upstream project page')
            [CompletionResult]::new('--raw', '--raw', [CompletionResultType]::ParameterName, 'Print identifiers as plain text, or enriched RAD candidates as JSON lines with `--enrich`')
            [CompletionResult]::new('--enrich', '--enrich', [CompletionResultType]::ParameterName, 'Fill missing metadata of gathered research activities from public services, and show what was found')
            [CompletionResult]::new('-t', '-t', [CompletionResultType]::ParameterName, 'Use compact check output and suppress the discovery table')
            [CompletionResult]::new('--terse', '--terse', [CompletionResultType]::ParameterName, 'Use compact check output and suppress the discovery table')
            [CompletionResult]::new('--resolve', '--resolve', [CompletionResultType]::ParameterName, 'Resolve supported identifiers through their metadata providers')
            [CompletionResult]::new('--scrape', '--scrape', [CompletionResultType]::ParameterName, 'Extract research activity fields from HTML pages with explicit CSS selectors')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;import' {
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Path to configuration file (JSON, JSONC, or YAML)')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to configuration file (JSON, JSONC, or YAML)')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regular expression patterns used to include files')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regular expression patterns used to exclude files')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regular expression patterns used to exclude files')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Directory where imported content is saved')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Directory where imported content is saved')
            [CompletionResult]::new('--archive-format', '--archive-format', [CompletionResultType]::ParameterName, 'Force archive handling and bypass content inference')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Save imported files directly beneath the output directory')
            [CompletionResult]::new('--flatten', '--flatten', [CompletionResultType]::ParameterName, 'Save imported files directly beneath the output directory')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Replace existing files or directories at selected output paths')
            [CompletionResult]::new('--clobber', '--clobber', [CompletionResultType]::ParameterName, 'Replace existing files or directories at selected output paths')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('model', 'model', [CompletionResultType]::ParameterValue, 'Import model metadata into the local database')
            [CompletionResult]::new('spec', 'spec', [CompletionResultType]::ParameterValue, 'Import endpoint resources from an API specification')
            [CompletionResult]::new('openapi', 'openapi', [CompletionResultType]::ParameterValue, 'Import endpoint resources from an API specification')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;load' {
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Path to configuration file (JSON, JSONC, or YAML)')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to configuration file (JSON, JSONC, or YAML)')
            [CompletionResult]::new('--filter', '--filter', [CompletionResultType]::ParameterName, 'Regular expression patterns used to include files')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regular expression patterns used to exclude files')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regular expression patterns used to exclude files')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Directory where imported content is saved')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Directory where imported content is saved')
            [CompletionResult]::new('--archive-format', '--archive-format', [CompletionResultType]::ParameterName, 'Force archive handling and bypass content inference')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-f', '-f', [CompletionResultType]::ParameterName, 'Save imported files directly beneath the output directory')
            [CompletionResult]::new('--flatten', '--flatten', [CompletionResultType]::ParameterName, 'Save imported files directly beneath the output directory')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Replace existing files or directories at selected output paths')
            [CompletionResult]::new('--clobber', '--clobber', [CompletionResultType]::ParameterName, 'Replace existing files or directories at selected output paths')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('model', 'model', [CompletionResultType]::ParameterValue, 'Import model metadata into the local database')
            [CompletionResult]::new('spec', 'spec', [CompletionResultType]::ParameterValue, 'Import endpoint resources from an API specification')
            [CompletionResult]::new('openapi', 'openapi', [CompletionResultType]::ParameterValue, 'Import endpoint resources from an API specification')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;import;model' {
            [CompletionResult]::new('--model-file', '--model-file', [CompletionResultType]::ParameterName, 'URI or local path to a model list file')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Path to an application configuration file listing models')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to an application configuration file listing models')
            [CompletionResult]::new('--search-limit', '--search-limit', [CompletionResultType]::ParameterName, 'Maximum number of Hugging Face repositories to search')
            [CompletionResult]::new('--minimum-popularity', '--minimum-popularity', [CompletionResultType]::ParameterName, 'Minimum downloads required for a GGUF fallback repository')
            [CompletionResult]::new('--sync', '--sync', [CompletionResultType]::ParameterName, 'Synchronize resolved models with configured inference applications')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--no-fallback', '--no-fallback', [CompletionResultType]::ParameterName, 'Disable automatic GGUF fallback repository discovery')
            [CompletionResult]::new('--interactive', '--interactive', [CompletionResultType]::ParameterName, 'Open an interactive picker when fallback finds multiple repositories')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Assume synchronized models exist under the models directory')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Preview resolution and synchronization without writes')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Preview resolution and synchronization without writes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;load;model' {
            [CompletionResult]::new('--model-file', '--model-file', [CompletionResultType]::ParameterName, 'URI or local path to a model list file')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Path to an application configuration file listing models')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to an application configuration file listing models')
            [CompletionResult]::new('--search-limit', '--search-limit', [CompletionResultType]::ParameterName, 'Maximum number of Hugging Face repositories to search')
            [CompletionResult]::new('--minimum-popularity', '--minimum-popularity', [CompletionResultType]::ParameterName, 'Minimum downloads required for a GGUF fallback repository')
            [CompletionResult]::new('--sync', '--sync', [CompletionResultType]::ParameterName, 'Synchronize resolved models with configured inference applications')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--no-fallback', '--no-fallback', [CompletionResultType]::ParameterName, 'Disable automatic GGUF fallback repository discovery')
            [CompletionResult]::new('--interactive', '--interactive', [CompletionResultType]::ParameterName, 'Open an interactive picker when fallback finds multiple repositories')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Assume synchronized models exist under the models directory')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Preview resolution and synchronization without writes')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Preview resolution and synchronization without writes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;import;spec' {
            [CompletionResult]::new('--name', '--name', [CompletionResultType]::ParameterName, 'Endpoint template name to place on the generated object')
            [CompletionResult]::new('--domain', '--domain', [CompletionResultType]::ParameterName, 'API domain for the generated endpoint object')
            [CompletionResult]::new('--root', '--root', [CompletionResultType]::ParameterName, 'Optional API root path for the generated endpoint object')
            [CompletionResult]::new('--auth-token', '--auth-token', [CompletionResultType]::ParameterName, 'Optional bearer token value for the generated endpoint object')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Write generated endpoint JSON to this file')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Write generated endpoint JSON to this file')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Print generated endpoint JSON without writing a file')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Print generated endpoint JSON without writing a file')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;import;openapi' {
            [CompletionResult]::new('--name', '--name', [CompletionResultType]::ParameterName, 'Endpoint template name to place on the generated object')
            [CompletionResult]::new('--domain', '--domain', [CompletionResultType]::ParameterName, 'API domain for the generated endpoint object')
            [CompletionResult]::new('--root', '--root', [CompletionResultType]::ParameterName, 'Optional API root path for the generated endpoint object')
            [CompletionResult]::new('--auth-token', '--auth-token', [CompletionResultType]::ParameterName, 'Optional bearer token value for the generated endpoint object')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Write generated endpoint JSON to this file')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Write generated endpoint JSON to this file')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Print generated endpoint JSON without writing a file')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Print generated endpoint JSON without writing a file')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;load;spec' {
            [CompletionResult]::new('--name', '--name', [CompletionResultType]::ParameterName, 'Endpoint template name to place on the generated object')
            [CompletionResult]::new('--domain', '--domain', [CompletionResultType]::ParameterName, 'API domain for the generated endpoint object')
            [CompletionResult]::new('--root', '--root', [CompletionResultType]::ParameterName, 'Optional API root path for the generated endpoint object')
            [CompletionResult]::new('--auth-token', '--auth-token', [CompletionResultType]::ParameterName, 'Optional bearer token value for the generated endpoint object')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Write generated endpoint JSON to this file')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Write generated endpoint JSON to this file')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Print generated endpoint JSON without writing a file')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Print generated endpoint JSON without writing a file')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;load;openapi' {
            [CompletionResult]::new('--name', '--name', [CompletionResultType]::ParameterName, 'Endpoint template name to place on the generated object')
            [CompletionResult]::new('--domain', '--domain', [CompletionResultType]::ParameterName, 'API domain for the generated endpoint object')
            [CompletionResult]::new('--root', '--root', [CompletionResultType]::ParameterName, 'Optional API root path for the generated endpoint object')
            [CompletionResult]::new('--auth-token', '--auth-token', [CompletionResultType]::ParameterName, 'Optional bearer token value for the generated endpoint object')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Write generated endpoint JSON to this file')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Write generated endpoint JSON to this file')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Print generated endpoint JSON without writing a file')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Print generated endpoint JSON without writing a file')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;import;help' {
            [CompletionResult]::new('model', 'model', [CompletionResultType]::ParameterValue, 'Import model metadata into the local database')
            [CompletionResult]::new('spec', 'spec', [CompletionResultType]::ParameterValue, 'Import endpoint resources from an API specification')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;import;help;model' {
            break
        }
        'acorn;import;help;spec' {
            break
        }
        'acorn;import;help;help' {
            break
        }
        'acorn;load;help' {
            [CompletionResult]::new('model', 'model', [CompletionResultType]::ParameterValue, 'Import model metadata into the local database')
            [CompletionResult]::new('spec', 'spec', [CompletionResultType]::ParameterValue, 'Import endpoint resources from an API specification')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;load;help;model' {
            break
        }
        'acorn;load;help;spec' {
            break
        }
        'acorn;load;help;help' {
            break
        }
        'acorn;intake' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('review', 'review', [CompletionResultType]::ParameterValue, 'Capture remote intake, review exact items, then admit only the selection')
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Graduate a local index, or poll the configured GitLab intake worker')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export a reviewed project change as a unified diff and JSON receipt')
            [CompletionResult]::new('deliver', 'deliver', [CompletionResultType]::ParameterValue, 'Deliver ready durable callback intents once, without running a bot')
            [CompletionResult]::new('stage', 'stage', [CompletionResultType]::ParameterValue, 'Stage JSONL from a local path, file URI, or GitLab file URL for local review')
            [CompletionResult]::new('inspect', 'inspect', [CompletionResultType]::ParameterValue, 'Inspect a staged batch, including project routes and proposed diffs')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply one staged proposal or reviewed batch')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;intake;review' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('candidate', 'candidate', [CompletionResultType]::ParameterValue, 'Review or admit one discovery draft to an explicitly selected local SQLite database')
            [CompletionResult]::new('admit', 'admit', [CompletionResultType]::ParameterValue, 'Admit retained selected items without running workers or callbacks')
            [CompletionResult]::new('capture', 'capture', [CompletionResultType]::ParameterValue, 'Fetch one bounded source without opening or modifying the operation queue')
            [CompletionResult]::new('sources', 'sources', [CompletionResultType]::ParameterValue, 'Inspect source and existing database identity offline before capture')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;intake;review;candidate' {
            [CompletionResult]::new('--database', '--database', [CompletionResultType]::ParameterName, 'Existing local candidate database; preview does not migrate it')
            [CompletionResult]::new('--draft', '--draft', [CompletionResultType]::ParameterName, 'Discovery draft JSON containing data, identities and provenance')
            [CompletionResult]::new('--expected', '--expected', [CompletionResultType]::ParameterName, 'Exact previously returned review JSON; required for admission')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm this reviewed database write')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;intake;review;admit' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Original ACRE configuration')
            [CompletionResult]::new('--review', '--review', [CompletionResultType]::ParameterName, 'Private capture file')
            [CompletionResult]::new('--sha256', '--sha256', [CompletionResultType]::ParameterName, 'Exact captured SHA-256')
            [CompletionResult]::new('--item-id', '--item-id', [CompletionResultType]::ParameterName, 'Exact captured item identity; repeat for each selected item')
            [CompletionResult]::new('--receipts', '--receipts', [CompletionResultType]::ParameterName, 'New private file for durable per-item receipts')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm this exact selection and local queue write')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;intake;review;capture' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'ACRE configuration used to authorize the source')
            [CompletionResult]::new('--origin', '--origin', [CompletionResultType]::ParameterName, 'Exact HTTPS GitLab origin bound to the credential')
            [CompletionResult]::new('--kind', '--kind', [CompletionResultType]::ParameterName, 'Capture the configured JSONL inbox or merge-request notes')
            [CompletionResult]::new('--after', '--after', [CompletionResultType]::ParameterName, 'GitLab after date for notes (YYYY-MM-DD)')
            [CompletionResult]::new('--before', '--before', [CompletionResultType]::ParameterName, 'GitLab before date for notes, at most 31 days after start')
            [CompletionResult]::new('--binding', '--binding', [CompletionResultType]::ParameterName, 'Source binding returned by sources')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'New private capture file (contains original submissions)')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm read-only network access to the displayed source')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;intake;review;sources' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'ACRE configuration used to authorize the source')
            [CompletionResult]::new('--origin', '--origin', [CompletionResultType]::ParameterName, 'Exact HTTPS GitLab origin bound to the credential')
            [CompletionResult]::new('--kind', '--kind', [CompletionResultType]::ParameterName, 'Capture the configured JSONL inbox or merge-request notes')
            [CompletionResult]::new('--after', '--after', [CompletionResultType]::ParameterName, 'GitLab after date for notes (YYYY-MM-DD)')
            [CompletionResult]::new('--before', '--before', [CompletionResultType]::ParameterName, 'GitLab before date for notes, at most 31 days after start')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;intake;review;help' {
            [CompletionResult]::new('candidate', 'candidate', [CompletionResultType]::ParameterValue, 'Review or admit one discovery draft to an explicitly selected local SQLite database')
            [CompletionResult]::new('admit', 'admit', [CompletionResultType]::ParameterValue, 'Admit retained selected items without running workers or callbacks')
            [CompletionResult]::new('capture', 'capture', [CompletionResultType]::ParameterValue, 'Fetch one bounded source without opening or modifying the operation queue')
            [CompletionResult]::new('sources', 'sources', [CompletionResultType]::ParameterValue, 'Inspect source and existing database identity offline before capture')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;intake;review;help;candidate' {
            break
        }
        'acorn;intake;review;help;admit' {
            break
        }
        'acorn;intake;review;help;capture' {
            break
        }
        'acorn;intake;review;help;sources' {
            break
        }
        'acorn;intake;review;help;help' {
            break
        }
        'acorn;intake;run' {
            [CompletionResult]::new('--accept', '--accept', [CompletionResultType]::ParameterName, 'Accept a reviewed entry; repeat for multiple entries. Requires the preview digest')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit ACRE configuration for the GitLab worker; mutually exclusive with --index')
            [CompletionResult]::new('--expected-digest', '--expected-digest', [CompletionResultType]::ParameterName, 'Require the exact SHA-256 digest from a previous preview, including when using --force')
            [CompletionResult]::new('--index', '--index', [CompletionResultType]::ParameterName, 'Local JSON, JSONC, YAML, or ZONF index to graduate; mutually exclusive with --config')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Preview local graduation without writing, even when combined with --force or --interactive')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Accept every eligible local graduation without prompting; preserves validation and backups')
            [CompletionResult]::new('--interactive', '--interactive', [CompletionResultType]::ParameterName, 'Select local promotions with Yes / No buttons and confirm the final write')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;intake;export' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit ACRE configuration used for admission')
            [CompletionResult]::new('--submission-id', '--submission-id', [CompletionResultType]::ParameterName, 'Stable UUID from the submission envelope')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Destination for the UTF-8 unified diff')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;intake;deliver' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit ACRE configuration used for intake and reporting')
            [CompletionResult]::new('--review', '--review', [CompletionResultType]::ParameterName, 'Exact JSON review produced by --preview')
            [CompletionResult]::new('--sha256', '--sha256', [CompletionResultType]::ParameterName, 'SHA-256 shown by the reviewed preview')
            [CompletionResult]::new('--callback-id', '--callback-id', [CompletionResultType]::ParameterName, 'Exact reviewed callback identity; repeat to select multiple callbacks')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--preview', '--preview', [CompletionResultType]::ParameterName, 'Inspect eligible callbacks without changing the queue or contacting destinations')
            [CompletionResult]::new('--receipts', '--receipts', [CompletionResultType]::ParameterName, 'Read durable outcomes for a prior reviewed selection without sending')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm the exact selected callback POSTs')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;intake;stage' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit ACRE configuration with local folder destinations')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'LF-terminated JSONL source: local path, file:///path, or https://host/project/-/raw/ref/path')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--batch', '--batch', [CompletionResultType]::ParameterName, 'Stage all lines as one reviewable multi-project batch')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;intake;inspect' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit ACRE configuration used for staging')
            [CompletionResult]::new('--batch-id', '--batch-id', [CompletionResultType]::ParameterName, 'Stable ID returned by `intake stage --batch`')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;intake;apply' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit ACRE configuration used for staging')
            [CompletionResult]::new('--submission-id', '--submission-id', [CompletionResultType]::ParameterName, 'Stable UUID from the submission envelope')
            [CompletionResult]::new('--batch-id', '--batch-id', [CompletionResultType]::ParameterName, 'Stable ID returned by `intake stage --batch`')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Confirm the reviewed proposal or batch without prompting (required when input or output is redirected)')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;intake;help' {
            [CompletionResult]::new('review', 'review', [CompletionResultType]::ParameterValue, 'Capture remote intake, review exact items, then admit only the selection')
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Graduate a local index, or poll the configured GitLab intake worker')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export a reviewed project change as a unified diff and JSON receipt')
            [CompletionResult]::new('deliver', 'deliver', [CompletionResultType]::ParameterValue, 'Deliver ready durable callback intents once, without running a bot')
            [CompletionResult]::new('stage', 'stage', [CompletionResultType]::ParameterValue, 'Stage JSONL from a local path, file URI, or GitLab file URL for local review')
            [CompletionResult]::new('inspect', 'inspect', [CompletionResultType]::ParameterValue, 'Inspect a staged batch, including project routes and proposed diffs')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply one staged proposal or reviewed batch')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;intake;help;review' {
            [CompletionResult]::new('candidate', 'candidate', [CompletionResultType]::ParameterValue, 'Review or admit one discovery draft to an explicitly selected local SQLite database')
            [CompletionResult]::new('admit', 'admit', [CompletionResultType]::ParameterValue, 'Admit retained selected items without running workers or callbacks')
            [CompletionResult]::new('capture', 'capture', [CompletionResultType]::ParameterValue, 'Fetch one bounded source without opening or modifying the operation queue')
            [CompletionResult]::new('sources', 'sources', [CompletionResultType]::ParameterValue, 'Inspect source and existing database identity offline before capture')
            break
        }
        'acorn;intake;help;review;candidate' {
            break
        }
        'acorn;intake;help;review;admit' {
            break
        }
        'acorn;intake;help;review;capture' {
            break
        }
        'acorn;intake;help;review;sources' {
            break
        }
        'acorn;intake;help;run' {
            break
        }
        'acorn;intake;help;export' {
            break
        }
        'acorn;intake;help;deliver' {
            break
        }
        'acorn;intake;help;stage' {
            break
        }
        'acorn;intake;help;inspect' {
            break
        }
        'acorn;intake;help;apply' {
            break
        }
        'acorn;intake;help;help' {
            break
        }
        'acorn;link' {
            [CompletionResult]::new('-b', '-b', [CompletionResultType]::ParameterName, 'Process files that were changed in a given Git branch')
            [CompletionResult]::new('--branch', '--branch', [CompletionResultType]::ParameterName, 'Process files that were changed in a given Git branch')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Process files that were changed in a given Git commit')
            [CompletionResult]::new('--commit', '--commit', [CompletionResultType]::ParameterName, 'Process files that were changed in a given Git commit')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to application configuration containing Rhai quality gates')
            [CompletionResult]::new('-i', '-i', [CompletionResultType]::ParameterName, 'Regex pattern applied to absolute paths of files that determines whether they should be included in processing')
            [CompletionResult]::new('--ignore', '--ignore', [CompletionResultType]::ParameterName, 'Regex pattern applied to absolute paths of files that determines whether they should be included in processing')
            [CompletionResult]::new('-s', '-s', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('--standard', '--standard', [CompletionResultType]::ParameterName, 'Metadata standard to validate against')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Run link without making changes to target file(s). Will print a diff of changes')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Run link without making changes to target file(s). Will print a diff of changes')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Run link without making changes to target file(s). Will print a diff of changes')
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Processes files that were changed in a given merge request (Gitlab) or pull request (GitHub)')
            [CompletionResult]::new('--merge-request', '--merge-request', [CompletionResultType]::ParameterName, 'Processes files that were changed in a given merge request (Gitlab) or pull request (GitHub)')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;mcp' {
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Explicit application configuration; otherwise use project discovery')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('call', 'call', [CompletionResultType]::ParameterValue, 'Call one configured and currently advertised MCP tool')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List configured tools currently advertised by one MCP server')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;mcp;call' {
            [CompletionResult]::new('--arguments', '--arguments', [CompletionResultType]::ParameterName, 'JSON object supplied as MCP tool arguments')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--allow-mutation', '--allow-mutation', [CompletionResultType]::ParameterName, 'Permit tools configured with mutation, destructive, or filesystem-write effects')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;mcp;list' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;mcp;help' {
            [CompletionResult]::new('call', 'call', [CompletionResultType]::ParameterValue, 'Call one configured and currently advertised MCP tool')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List configured tools currently advertised by one MCP server')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;mcp;help;call' {
            break
        }
        'acorn;mcp;help;list' {
            break
        }
        'acorn;mcp;help;help' {
            break
        }
        'acorn;report' {
            [CompletionResult]::new('--prepared', '--prepared', [CompletionResultType]::ParameterName, 'Review or publish retained request.json and report.pdf bytes without regenerating the PDF')
            [CompletionResult]::new('--reviewed-digest', '--reviewed-digest', [CompletionResultType]::ParameterName, 'Exact digest returned by the prepared report dry run; required before publication')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Application configuration containing PowerAutomate project mappings')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Application configuration containing PowerAutomate project mappings')
            [CompletionResult]::new('--commit', '--commit', [CompletionResultType]::ParameterName, 'Exact merged default-branch commit used as report input')
            [CompletionResult]::new('--from', '--from', [CompletionResultType]::ParameterName, 'Inclusive lower bound: YYYY-MM-DD, DDMMM, MMM, or RFC 3339 timestamp with an offset')
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Generate PDF, PowerPoint, or both; repeat or separate values with commas')
            [CompletionResult]::new('--through', '--through', [CompletionResultType]::ParameterName, 'Exclusive upper bound; MMM includes its final day. Defaults to the end of --from MMM')
            [CompletionResult]::new('--root', '--root', [CompletionResultType]::ParameterName, 'Repository checkout root containing configured project paths')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Directory for generated reports and failure diagnostics')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Directory for generated reports and failure diagnostics')
            [CompletionResult]::new('--project', '--project', [CompletionResultType]::ParameterName, 'Restrict reporting to selected configured project identifiers')
            [CompletionResult]::new('--reference', '--reference', [CompletionResultType]::ParameterName, 'PowerPoint reference template, relative to each selected project index')
            [CompletionResult]::new('--pipeline-id', '--pipeline-id', [CompletionResultType]::ParameterName, 'GitLab pipeline identifier recorded in the manifest')
            [CompletionResult]::new('--job-id', '--job-id', [CompletionResultType]::ParameterName, 'GitLab job identifier recorded in the manifest')
            [CompletionResult]::new('--chrome-path', '--chrome-path', [CompletionResultType]::ParameterName, 'Path to Chromium executable used for PDF rendering')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--combine', '--combine', [CompletionResultType]::ParameterName, 'Write one local PDF containing the title, selected projects, and final legend')
            [CompletionResult]::new('--full-timestamp', '--full-timestamp', [CompletionResultType]::ParameterName, 'Show the full date and time in report PDFs instead of month and day')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Generate local artifacts and manifests without GitLab publication or callbacks')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Generate local artifacts and manifests without GitLab publication or callbacks')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;say' {
            [CompletionResult]::new('--wrap', '--wrap', [CompletionResultType]::ParameterName, 'Maximum text width before wrapping to a new line')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;swhid' {
            [CompletionResult]::new('--kind', '--kind', [CompletionResultType]::ParameterName, 'Object source to calculate')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Git revision expression or annotated tag name')
            [CompletionResult]::new('--reference', '--reference', [CompletionResultType]::ParameterName, 'Git revision expression or annotated tag name')
            [CompletionResult]::new('--verify', '--verify', [CompletionResultType]::ParameterName, 'Verify the calculated core object against this SWHID')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--raw', '--raw', [CompletionResultType]::ParameterName, 'Print only the calculated identifier')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;skill' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;serve' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('assistant', 'assistant', [CompletionResultType]::ParameterValue, 'Assistant service for Oakley')
            [CompletionResult]::new('bot', 'bot', [CompletionResultType]::ParameterValue, 'Webhook/API bot server that polls GitLab for merge request note events')
            [CompletionResult]::new('grpc', 'grpc', [CompletionResultType]::ParameterValue, 'Authenticated Protobuf/gRPC server')
            [CompletionResult]::new('mcp', 'mcp', [CompletionResultType]::ParameterValue, 'Model context protocol (MCP) server')
            [CompletionResult]::new('rpc', 'rpc', [CompletionResultType]::ParameterValue, 'Authenticated JSON-RPC HTTP server')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;serve;assistant' {
            [CompletionResult]::new('--access-file', '--access-file', [CompletionResultType]::ParameterName, 'File holding the access bearer that Oakley''s settings ask for')
            [CompletionResult]::new('--agent', '--agent', [CompletionResultType]::ParameterName, 'Answer through an agent installed on this computer, with its tools turned off: claude, codex, copilot or opencode')
            [CompletionResult]::new('--base-url', '--base-url', [CompletionResultType]::ParameterName, 'Base URL of an OpenAI-compatible provider: HTTPS, or HTTP on this computer [default: http://127.0.0.1:11434/v1, Ollama]')
            [CompletionResult]::new('--bind', '--bind', [CompletionResultType]::ParameterName, 'Address to listen on [default: 127.0.0.1:8787]')
            [CompletionResult]::new('--executable', '--executable', [CompletionResultType]::ParameterName, 'Path or command name of the agent''s ACP program [default: claude-agent-acp, codex-acp, copilot or opencode]')
            [CompletionResult]::new('--model', '--model', [CompletionResultType]::ParameterName, 'Model name sent to the provider or agent; required with --base-url [default: llama3.1:8b, or the agent''s own choice]')
            [CompletionResult]::new('--origin', '--origin', [CompletionResultType]::ParameterName, 'Exact browser origin allowed to call the service; repeat for more [default: https://acorn.ornl.gov, the published web app]')
            [CompletionResult]::new('--privacy-notice', '--privacy-notice', [CompletionResultType]::ParameterName, 'Replace the notice that Oakley shows before asking for consent. The default says where messages go, which is usually enough')
            [CompletionResult]::new('--profile', '--profile', [CompletionResultType]::ParameterName, 'Assistant that apps other than Oakley can open: general, research or a configured one; repeat for more [default: the configured ones]')
            [CompletionResult]::new('--provider', '--provider', [CompletionResultType]::ParameterName, 'Model provider: openai-compatible, acp for an installed agent, or fixture for fixed test replies [default: openai-compatible with --base-url, acp with --agent, or the configured one]')
            [CompletionResult]::new('--provider-key-file', '--provider-key-file', [CompletionResultType]::ParameterName, 'File holding the provider key')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--print-access', '--print-access', [CompletionResultType]::ParameterName, 'Print the access bearer first when standard output is not a terminal. A terminal always shows it')
            [CompletionResult]::new('--supervised', '--supervised', [CompletionResultType]::ParameterName, 'Take the settings as one line of JSON on standard input, and stop when that input closes. acornd starts the service this way')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;serve;bot' {
            [CompletionResult]::new('-b', '-b', [CompletionResultType]::ParameterName, 'Address and port for the bot HTTP server to bind to')
            [CompletionResult]::new('--bind', '--bind', [CompletionResultType]::ParameterName, 'Address and port for the bot HTTP server to bind to')
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Port for the bot HTTP server to bind to')
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Port for the bot HTTP server to bind to')
            [CompletionResult]::new('--after', '--after', [CompletionResultType]::ParameterName, 'Initial ISO 8601 timestamp to start polling from')
            [CompletionResult]::new('--poll-interval', '--poll-interval', [CompletionResultType]::ParameterName, 'Polling interval in seconds')
            [CompletionResult]::new('-R', '-R ', [CompletionResultType]::ParameterName, 'Container runtime (docker, podman, apptainer)')
            [CompletionResult]::new('--runtime', '--runtime', [CompletionResultType]::ParameterName, 'Container runtime (docker, podman, apptainer)')
            [CompletionResult]::new('--event-source', '--event-source', [CompletionResultType]::ParameterName, 'Event delivery source')
            [CompletionResult]::new('--public-url', '--public-url', [CompletionResultType]::ParameterName, 'Externally reachable HTTPS base URL for webhook delivery')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Application configuration containing deployment-owned workflow policy')
            [CompletionResult]::new('--host', '--host', [CompletionResultType]::ParameterName, 'SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias)')
            [CompletionResult]::new('--context', '--context', [CompletionResultType]::ParameterName, 'Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--register-webhook', '--register-webhook', [CompletionResultType]::ParameterName, 'Register the project webhook before starting')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Run as detached container/service instead of foreground/in-process')
            [CompletionResult]::new('--detach', '--detach', [CompletionResultType]::ParameterName, 'Run as detached container/service instead of foreground/in-process')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;serve;grpc' {
            [CompletionResult]::new('--bind', '--bind', [CompletionResultType]::ParameterName, 'Address for the authenticated gRPC endpoint')
            [CompletionResult]::new('--host', '--host', [CompletionResultType]::ParameterName, 'SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias)')
            [CompletionResult]::new('--context', '--context', [CompletionResultType]::ParameterName, 'Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)')
            [CompletionResult]::new('-R', '-R ', [CompletionResultType]::ParameterName, 'Container runtime for detached execution')
            [CompletionResult]::new('--runtime', '--runtime', [CompletionResultType]::ParameterName, 'Container runtime for detached execution')
            [CompletionResult]::new('--tls-cert', '--tls-cert', [CompletionResultType]::ParameterName, 'PEM-encoded TLS certificate chain')
            [CompletionResult]::new('--tls-key', '--tls-key', [CompletionResultType]::ParameterName, 'PEM-encoded TLS private key')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--allow-mutation', '--allow-mutation', [CompletionResultType]::ParameterName, 'Enable registered mutating operations')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Run as detached container/service instead of foreground/in-process')
            [CompletionResult]::new('--detach', '--detach', [CompletionResultType]::ParameterName, 'Run as detached container/service instead of foreground/in-process')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;serve;mcp' {
            [CompletionResult]::new('--host', '--host', [CompletionResultType]::ParameterName, 'SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias)')
            [CompletionResult]::new('--context', '--context', [CompletionResultType]::ParameterName, 'Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)')
            [CompletionResult]::new('-R', '-R ', [CompletionResultType]::ParameterName, 'Container runtime for detached execution')
            [CompletionResult]::new('--runtime', '--runtime', [CompletionResultType]::ParameterName, 'Container runtime for detached execution')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--allow-mutation', '--allow-mutation', [CompletionResultType]::ParameterName, 'Enable persistent mutating tools')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Run as detached container/service instead of foreground/in-process')
            [CompletionResult]::new('--detach', '--detach', [CompletionResultType]::ParameterName, 'Run as detached container/service instead of foreground/in-process')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;serve;rpc' {
            [CompletionResult]::new('--bind', '--bind', [CompletionResultType]::ParameterName, 'Address for the authenticated JSON-RPC HTTP endpoint')
            [CompletionResult]::new('--host', '--host', [CompletionResultType]::ParameterName, 'SSH URI or alias of the remote host (e.g. ssh://user@host, my-alias)')
            [CompletionResult]::new('--context', '--context', [CompletionResultType]::ParameterName, 'Docker context / Podman connection name (from `docker context ls` / `podman system connection ls`)')
            [CompletionResult]::new('-R', '-R ', [CompletionResultType]::ParameterName, 'Container runtime for detached execution')
            [CompletionResult]::new('--runtime', '--runtime', [CompletionResultType]::ParameterName, 'Container runtime for detached execution')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--allow-mutation', '--allow-mutation', [CompletionResultType]::ParameterName, 'Enable registered mutating operations')
            [CompletionResult]::new('-d', '-d', [CompletionResultType]::ParameterName, 'Run as detached container/service instead of foreground/in-process')
            [CompletionResult]::new('--detach', '--detach', [CompletionResultType]::ParameterName, 'Run as detached container/service instead of foreground/in-process')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;serve;help' {
            [CompletionResult]::new('assistant', 'assistant', [CompletionResultType]::ParameterValue, 'Assistant service for Oakley')
            [CompletionResult]::new('bot', 'bot', [CompletionResultType]::ParameterValue, 'Webhook/API bot server that polls GitLab for merge request note events')
            [CompletionResult]::new('grpc', 'grpc', [CompletionResultType]::ParameterValue, 'Authenticated Protobuf/gRPC server')
            [CompletionResult]::new('mcp', 'mcp', [CompletionResultType]::ParameterValue, 'Model context protocol (MCP) server')
            [CompletionResult]::new('rpc', 'rpc', [CompletionResultType]::ParameterValue, 'Authenticated JSON-RPC HTTP server')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;serve;help;assistant' {
            break
        }
        'acorn;serve;help;bot' {
            break
        }
        'acorn;serve;help;grpc' {
            break
        }
        'acorn;serve;help;mcp' {
            break
        }
        'acorn;serve;help;rpc' {
            break
        }
        'acorn;serve;help;help' {
            break
        }
        'acorn;sync' {
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Path to ACORN configuration file (JSON, JSONC, or YAML)')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to ACORN configuration file (JSON, JSONC, or YAML)')
            [CompletionResult]::new('--model-file', '--model-file', [CompletionResultType]::ParameterName, 'URI or local path to a model list file')
            [CompletionResult]::new('--models-dir', '--models-dir', [CompletionResultType]::ParameterName, 'Default directory where downloaded model weights live (overrides config)')
            [CompletionResult]::new('--opencode-config', '--opencode-config', [CompletionResultType]::ParameterName, 'Path to OpenCode configuration file (overrides config)')
            [CompletionResult]::new('--llama-swap-config', '--llama-swap-config', [CompletionResultType]::ParameterName, 'Path to llama-swap configuration file (overrides config)')
            [CompletionResult]::new('--vscode-config', '--vscode-config', [CompletionResultType]::ParameterName, 'Path to VS Code `chatLanguageModels.json` (overrides config)')
            [CompletionResult]::new('--vscode-mcp-config', '--vscode-mcp-config', [CompletionResultType]::ParameterName, 'Path to VS Code workspace `mcp.json` (overrides default)')
            [CompletionResult]::new('--goose-config', '--goose-config', [CompletionResultType]::ParameterName, 'Path to Goose CLI `config.yaml` (overrides config)')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--force', '--force', [CompletionResultType]::ParameterName, 'Bypass command detection for explicitly included targets')
            [CompletionResult]::new('--assume-models', '--assume-models', [CompletionResultType]::ParameterName, 'Assume configured models exist without checking directories or GGUF files')
            [CompletionResult]::new('--no-fallback', '--no-fallback', [CompletionResultType]::ParameterName, 'Disable resolution through previously downloaded GGUF fallback repositories')
            [CompletionResult]::new('--opencode', '--opencode', [CompletionResultType]::ParameterName, 'Include OpenCode configuration synchronization')
            [CompletionResult]::new('--llama-swap', '--llama-swap', [CompletionResultType]::ParameterName, 'Include llama-swap configuration synchronization')
            [CompletionResult]::new('--vscode', '--vscode', [CompletionResultType]::ParameterName, 'Include VS Code custom endpoint configuration synchronization')
            [CompletionResult]::new('--goose', '--goose', [CompletionResultType]::ParameterName, 'Include Goose CLI configuration synchronization')
            [CompletionResult]::new('--mcp', '--mcp', [CompletionResultType]::ParameterName, 'Configure the ACORN MCP server in selected compatible clients')
            [CompletionResult]::new('--dry-run', '--dry-run', [CompletionResultType]::ParameterName, 'Preview changes without writing any files')
            [CompletionResult]::new('--what-if', '--what-if', [CompletionResultType]::ParameterName, 'Preview changes without writing any files')
            [CompletionResult]::new('--no-color', '--no-color', [CompletionResultType]::ParameterName, 'Disable color in dry-run output')
            [CompletionResult]::new('--prune', '--prune', [CompletionResultType]::ParameterName, 'Remove stale managed models from target configurations')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;tui' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;exec' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('automation', 'automation', [CompletionResultType]::ParameterValue, 'Run a trusted local Rhai automation script')
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Evaluate a script against supplied input and render findings')
            [CompletionResult]::new('check-safe', 'check-safe', [CompletionResultType]::ParameterValue, 'Check Rhai source without evaluating it')
            [CompletionResult]::new('hook', 'hook', [CompletionResultType]::ParameterValue, 'Validate or evaluate a manifest-authorized workflow hook')
            [CompletionResult]::new('manifest', 'manifest', [CompletionResultType]::ParameterValue, 'Validate executable-hook deployment manifests')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;exec;automation' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;exec;check' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;exec;check-safe' {
            [CompletionResult]::new('--format', '--format', [CompletionResultType]::ParameterName, 'Output format (json or markdown)')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;exec;hook' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply exact retained hook proposals after explicit review')
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Evaluate one hook without applying its proposals')
            [CompletionResult]::new('review', 'review', [CompletionResultType]::ParameterValue, 'Inspect capabilities, or evaluate against an exact prior inspection')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;exec;hook;apply' {
            [CompletionResult]::new('--review', '--review', [CompletionResultType]::ParameterName, 'JSON returned by consented hook evaluation')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--yes', '--yes', [CompletionResultType]::ParameterName, 'Authorize the exact reviewed writes')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;exec;hook;check' {
            [CompletionResult]::new('--manifest', '--manifest', [CompletionResultType]::ParameterName, 'Deployment manifest name or explicit manifest path')
            [CompletionResult]::new('--hook', '--hook', [CompletionResultType]::ParameterName, 'Workflow hook to evaluate')
            [CompletionResult]::new('--input', '--input', [CompletionResultType]::ParameterName, 'Input file to evaluate against')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;exec;hook;review' {
            [CompletionResult]::new('--script', '--script', [CompletionResultType]::ParameterName, 'Selected source script')
            [CompletionResult]::new('--manifest', '--manifest', [CompletionResultType]::ParameterName, 'Selected manifest')
            [CompletionResult]::new('--input', '--input', [CompletionResultType]::ParameterName, 'Selected input beneath root')
            [CompletionResult]::new('--root', '--root', [CompletionResultType]::ParameterName, 'Allowed common filesystem root')
            [CompletionResult]::new('--hook', '--hook', [CompletionResultType]::ParameterName, 'Authorized workflow hook')
            [CompletionResult]::new('--expected', '--expected', [CompletionResultType]::ParameterName, 'Exact prior inspection; supplying it authorizes evaluation, never writes')
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('--network', '--network', [CompletionResultType]::ParameterName, 'Permit only the manifest''s declared HTTPS reads during evaluation')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;exec;hook;help' {
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply exact retained hook proposals after explicit review')
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Evaluate one hook without applying its proposals')
            [CompletionResult]::new('review', 'review', [CompletionResultType]::ParameterValue, 'Inspect capabilities, or evaluate against an exact prior inspection')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;exec;hook;help;apply' {
            break
        }
        'acorn;exec;hook;help;check' {
            break
        }
        'acorn;exec;hook;help;review' {
            break
        }
        'acorn;exec;hook;help;help' {
            break
        }
        'acorn;exec;manifest' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Parse and validate a script manifest')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;exec;manifest;check' {
            [CompletionResult]::new('--watch-mode', '--watch-mode', [CompletionResultType]::ParameterName, 'Select automatic, native, or polling watch behavior')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Increase logging verbosity')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Decrease logging verbosity')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Re-run check or gather when input content changes')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'acorn;exec;manifest;help' {
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Parse and validate a script manifest')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;exec;manifest;help;check' {
            break
        }
        'acorn;exec;manifest;help;help' {
            break
        }
        'acorn;exec;help' {
            [CompletionResult]::new('automation', 'automation', [CompletionResultType]::ParameterValue, 'Run a trusted local Rhai automation script')
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Evaluate a script against supplied input and render findings')
            [CompletionResult]::new('check-safe', 'check-safe', [CompletionResultType]::ParameterValue, 'Check Rhai source without evaluating it')
            [CompletionResult]::new('hook', 'hook', [CompletionResultType]::ParameterValue, 'Validate or evaluate a manifest-authorized workflow hook')
            [CompletionResult]::new('manifest', 'manifest', [CompletionResultType]::ParameterValue, 'Validate executable-hook deployment manifests')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;exec;help;automation' {
            break
        }
        'acorn;exec;help;check' {
            break
        }
        'acorn;exec;help;check-safe' {
            break
        }
        'acorn;exec;help;hook' {
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply exact retained hook proposals after explicit review')
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Evaluate one hook without applying its proposals')
            [CompletionResult]::new('review', 'review', [CompletionResultType]::ParameterValue, 'Inspect capabilities, or evaluate against an exact prior inspection')
            break
        }
        'acorn;exec;help;hook;apply' {
            break
        }
        'acorn;exec;help;hook;check' {
            break
        }
        'acorn;exec;help;hook;review' {
            break
        }
        'acorn;exec;help;manifest' {
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Parse and validate a script manifest')
            break
        }
        'acorn;exec;help;manifest;check' {
            break
        }
        'acorn;exec;help;help' {
            break
        }
        'acorn;help' {
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Perform static analysis on research activity data and apply standardized best practices')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create research resources like GitLab runners, MCP servers, etc.')
            [CompletionResult]::new('daemon', 'daemon', [CompletionResultType]::ParameterValue, 'Manage the ACORN daemon and its configured jobs locally or over SSH')
            [CompletionResult]::new('doctor', 'doctor', [CompletionResultType]::ParameterValue, 'Diagnose and correct system requirements for using acorn')
            [CompletionResult]::new('diff', 'diff', [CompletionResultType]::ParameterValue, 'Compare files semantically or calculate pairwise similarity')
            [CompletionResult]::new('download', 'download', [CompletionResultType]::ParameterValue, 'Download research activity data from buckets or model weights for local inference')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export research activity data to a specific target')
            [CompletionResult]::new('infer', 'infer', [CompletionResultType]::ParameterValue, 'Run bounded inference through Needle or a configured prompt backend')
            [CompletionResult]::new('format', 'format', [CompletionResultType]::ParameterValue, 'Formats supported metadata standards in place (inherently includes some elements of `acorn check`)')
            [CompletionResult]::new('gather', 'gather', [CompletionResultType]::ParameterValue, 'Gather persistent identifiers from documents, URLs, or text')
            [CompletionResult]::new('import', 'import', [CompletionResultType]::ParameterValue, 'Import external metadata into ACORN')
            [CompletionResult]::new('intake', 'intake', [CompletionResultType]::ParameterValue, 'Process Power Automate JSONL intake and reviewed project changes')
            [CompletionResult]::new('link', 'link', [CompletionResultType]::ParameterValue, 'Add linked data context to research activity data')
            [CompletionResult]::new('mcp', 'mcp', [CompletionResultType]::ParameterValue, 'Discover and invoke allowlisted tools on configured MCP servers')
            [CompletionResult]::new('report', 'report', [CompletionResultType]::ParameterValue, 'Generate bounded artifacts and publish immutable GitLab packages')
            [CompletionResult]::new('say', 'say', [CompletionResultType]::ParameterValue, 'Show Oakley saying the supplied text.')
            [CompletionResult]::new('swhid', 'swhid', [CompletionResultType]::ParameterValue, 'Calculate or verify a Software Hash Identifier (SWHID)')
            [CompletionResult]::new('skill', 'skill', [CompletionResultType]::ParameterValue, 'Print the embedded ACORN skill path and copy agent instructions to clipboard')
            [CompletionResult]::new('serve', 'serve', [CompletionResultType]::ParameterValue, 'Start a server (assistant, bot, MCP, etc.)')
            [CompletionResult]::new('sync', 'sync', [CompletionResultType]::ParameterValue, 'Synchronize local inference configuration from ACORN model entries')
            [CompletionResult]::new('tui', 'tui', [CompletionResultType]::ParameterValue, 'Launch the interactive terminal user interface (TUI)')
            [CompletionResult]::new('exec', 'exec', [CompletionResultType]::ParameterValue, 'Execute constrained Rhai extensions')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'acorn;help;check' {
            break
        }
        'acorn;help;create' {
            [CompletionResult]::new('mcp', 'mcp', [CompletionResultType]::ParameterValue, 'Model context provider (MCP) server')
            [CompletionResult]::new('runner', 'runner', [CompletionResultType]::ParameterValue, 'GitLab runner')
            [CompletionResult]::new('bot', 'bot', [CompletionResultType]::ParameterValue, 'Bot server container')
            [CompletionResult]::new('secret', 'secret', [CompletionResultType]::ParameterValue, 'Cryptographically secure 256-bit secret')
            break
        }
        'acorn;help;create;mcp' {
            break
        }
        'acorn;help;create;runner' {
            break
        }
        'acorn;help;create;bot' {
            break
        }
        'acorn;help;create;secret' {
            break
        }
        'acorn;help;daemon' {
            [CompletionResult]::new('verify-bundle', 'verify-bundle', [CompletionResultType]::ParameterValue, 'Verify a signed paired release archive without installing it')
            [CompletionResult]::new('install', 'install', [CompletionResultType]::ParameterValue, 'Install or update the daemon service with a configuration file')
            [CompletionResult]::new('uninstall', 'uninstall', [CompletionResultType]::ParameterValue, 'Remove the registered user service')
            [CompletionResult]::new('start', 'start', [CompletionResultType]::ParameterValue, 'Start the registered user service')
            [CompletionResult]::new('stop', 'stop', [CompletionResultType]::ParameterValue, 'Stop the registered user service')
            [CompletionResult]::new('restart', 'restart', [CompletionResultType]::ParameterValue, 'Restart the registered user service')
            [CompletionResult]::new('service-status', 'service-status', [CompletionResultType]::ParameterValue, 'Show the user service manager''s status, and the assistant service''s state when acornd runs one')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List configured daemon jobs')
            [CompletionResult]::new('status', 'status', [CompletionResultType]::ParameterValue, 'Show a job and its latest run')
            [CompletionResult]::new('history', 'history', [CompletionResultType]::ParameterValue, 'Show a job''s recent runs')
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Queue a job immediately')
            [CompletionResult]::new('pause', 'pause', [CompletionResultType]::ParameterValue, 'Pause a configured job')
            [CompletionResult]::new('resume', 'resume', [CompletionResultType]::ParameterValue, 'Resume a configured job')
            [CompletionResult]::new('reload', 'reload', [CompletionResultType]::ParameterValue, 'Reload configured jobs atomically')
            break
        }
        'acorn;help;daemon;verify-bundle' {
            break
        }
        'acorn;help;daemon;install' {
            break
        }
        'acorn;help;daemon;uninstall' {
            break
        }
        'acorn;help;daemon;start' {
            break
        }
        'acorn;help;daemon;stop' {
            break
        }
        'acorn;help;daemon;restart' {
            break
        }
        'acorn;help;daemon;service-status' {
            break
        }
        'acorn;help;daemon;list' {
            break
        }
        'acorn;help;daemon;status' {
            break
        }
        'acorn;help;daemon;history' {
            break
        }
        'acorn;help;daemon;run' {
            break
        }
        'acorn;help;daemon;pause' {
            break
        }
        'acorn;help;daemon;resume' {
            break
        }
        'acorn;help;daemon;reload' {
            break
        }
        'acorn;help;doctor' {
            break
        }
        'acorn;help;diff' {
            break
        }
        'acorn;help;download' {
            [CompletionResult]::new('chromium', 'chromium', [CompletionResultType]::ParameterValue, 'Install the pinned Chromium build used by PDF export')
            [CompletionResult]::new('model', 'model', [CompletionResultType]::ParameterValue, 'Download model weights for use with ACORN research harnesses and local inference')
            [CompletionResult]::new('needle', 'needle', [CompletionResultType]::ParameterValue, 'Download and verify the pinned Needle 3 engine, model, and license for this platform')
            [CompletionResult]::new('reviewed', 'reviewed', [CompletionResultType]::ParameterValue, 'Preview immutable GitLab/public GGUF files and apply an exact reviewed transfer')
            [CompletionResult]::new('vale', 'vale', [CompletionResultType]::ParameterValue, 'Install the pinned Vale build used by prose analysis')
            break
        }
        'acorn;help;download;chromium' {
            break
        }
        'acorn;help;download;model' {
            break
        }
        'acorn;help;download;needle' {
            break
        }
        'acorn;help;download;reviewed' {
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Download an exact review into a new directory; emit verified file receipts')
            [CompletionResult]::new('plan', 'plan', [CompletionResultType]::ParameterValue, 'Read immutable file metadata and emit a review; no payload files are downloaded')
            break
        }
        'acorn;help;download;reviewed;apply' {
            break
        }
        'acorn;help;download;reviewed;plan' {
            break
        }
        'acorn;help;download;vale' {
            break
        }
        'acorn;help;export' {
            break
        }
        'acorn;help;infer' {
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Hydrate and run an embedded prompt or local Rhai script')
            break
        }
        'acorn;help;infer;run' {
            break
        }
        'acorn;help;format' {
            break
        }
        'acorn;help;gather' {
            break
        }
        'acorn;help;import' {
            [CompletionResult]::new('model', 'model', [CompletionResultType]::ParameterValue, 'Import model metadata into the local database')
            [CompletionResult]::new('spec', 'spec', [CompletionResultType]::ParameterValue, 'Import endpoint resources from an API specification')
            break
        }
        'acorn;help;import;model' {
            break
        }
        'acorn;help;import;spec' {
            break
        }
        'acorn;help;intake' {
            [CompletionResult]::new('review', 'review', [CompletionResultType]::ParameterValue, 'Capture remote intake, review exact items, then admit only the selection')
            [CompletionResult]::new('run', 'run', [CompletionResultType]::ParameterValue, 'Graduate a local index, or poll the configured GitLab intake worker')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export a reviewed project change as a unified diff and JSON receipt')
            [CompletionResult]::new('deliver', 'deliver', [CompletionResultType]::ParameterValue, 'Deliver ready durable callback intents once, without running a bot')
            [CompletionResult]::new('stage', 'stage', [CompletionResultType]::ParameterValue, 'Stage JSONL from a local path, file URI, or GitLab file URL for local review')
            [CompletionResult]::new('inspect', 'inspect', [CompletionResultType]::ParameterValue, 'Inspect a staged batch, including project routes and proposed diffs')
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply one staged proposal or reviewed batch')
            break
        }
        'acorn;help;intake;review' {
            [CompletionResult]::new('candidate', 'candidate', [CompletionResultType]::ParameterValue, 'Review or admit one discovery draft to an explicitly selected local SQLite database')
            [CompletionResult]::new('admit', 'admit', [CompletionResultType]::ParameterValue, 'Admit retained selected items without running workers or callbacks')
            [CompletionResult]::new('capture', 'capture', [CompletionResultType]::ParameterValue, 'Fetch one bounded source without opening or modifying the operation queue')
            [CompletionResult]::new('sources', 'sources', [CompletionResultType]::ParameterValue, 'Inspect source and existing database identity offline before capture')
            break
        }
        'acorn;help;intake;review;candidate' {
            break
        }
        'acorn;help;intake;review;admit' {
            break
        }
        'acorn;help;intake;review;capture' {
            break
        }
        'acorn;help;intake;review;sources' {
            break
        }
        'acorn;help;intake;run' {
            break
        }
        'acorn;help;intake;export' {
            break
        }
        'acorn;help;intake;deliver' {
            break
        }
        'acorn;help;intake;stage' {
            break
        }
        'acorn;help;intake;inspect' {
            break
        }
        'acorn;help;intake;apply' {
            break
        }
        'acorn;help;link' {
            break
        }
        'acorn;help;mcp' {
            [CompletionResult]::new('call', 'call', [CompletionResultType]::ParameterValue, 'Call one configured and currently advertised MCP tool')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List configured tools currently advertised by one MCP server')
            break
        }
        'acorn;help;mcp;call' {
            break
        }
        'acorn;help;mcp;list' {
            break
        }
        'acorn;help;report' {
            break
        }
        'acorn;help;say' {
            break
        }
        'acorn;help;swhid' {
            break
        }
        'acorn;help;skill' {
            break
        }
        'acorn;help;serve' {
            [CompletionResult]::new('assistant', 'assistant', [CompletionResultType]::ParameterValue, 'Assistant service for Oakley')
            [CompletionResult]::new('bot', 'bot', [CompletionResultType]::ParameterValue, 'Webhook/API bot server that polls GitLab for merge request note events')
            [CompletionResult]::new('grpc', 'grpc', [CompletionResultType]::ParameterValue, 'Authenticated Protobuf/gRPC server')
            [CompletionResult]::new('mcp', 'mcp', [CompletionResultType]::ParameterValue, 'Model context protocol (MCP) server')
            [CompletionResult]::new('rpc', 'rpc', [CompletionResultType]::ParameterValue, 'Authenticated JSON-RPC HTTP server')
            break
        }
        'acorn;help;serve;assistant' {
            break
        }
        'acorn;help;serve;bot' {
            break
        }
        'acorn;help;serve;grpc' {
            break
        }
        'acorn;help;serve;mcp' {
            break
        }
        'acorn;help;serve;rpc' {
            break
        }
        'acorn;help;sync' {
            break
        }
        'acorn;help;tui' {
            break
        }
        'acorn;help;exec' {
            [CompletionResult]::new('automation', 'automation', [CompletionResultType]::ParameterValue, 'Run a trusted local Rhai automation script')
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Evaluate a script against supplied input and render findings')
            [CompletionResult]::new('check-safe', 'check-safe', [CompletionResultType]::ParameterValue, 'Check Rhai source without evaluating it')
            [CompletionResult]::new('hook', 'hook', [CompletionResultType]::ParameterValue, 'Validate or evaluate a manifest-authorized workflow hook')
            [CompletionResult]::new('manifest', 'manifest', [CompletionResultType]::ParameterValue, 'Validate executable-hook deployment manifests')
            break
        }
        'acorn;help;exec;automation' {
            break
        }
        'acorn;help;exec;check' {
            break
        }
        'acorn;help;exec;check-safe' {
            break
        }
        'acorn;help;exec;hook' {
            [CompletionResult]::new('apply', 'apply', [CompletionResultType]::ParameterValue, 'Apply exact retained hook proposals after explicit review')
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Evaluate one hook without applying its proposals')
            [CompletionResult]::new('review', 'review', [CompletionResultType]::ParameterValue, 'Inspect capabilities, or evaluate against an exact prior inspection')
            break
        }
        'acorn;help;exec;hook;apply' {
            break
        }
        'acorn;help;exec;hook;check' {
            break
        }
        'acorn;help;exec;hook;review' {
            break
        }
        'acorn;help;exec;manifest' {
            [CompletionResult]::new('check', 'check', [CompletionResultType]::ParameterValue, 'Parse and validate a script manifest')
            break
        }
        'acorn;help;exec;manifest;check' {
            break
        }
        'acorn;help;help' {
            break
        }
    })

    $completions.Where{ $_.CompletionText -like "$wordToComplete*" } |
        Sort-Object -Property ListItemText
}
