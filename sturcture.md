telem/
├── Cargo.toml                         ← workspace root
├── Cargo.lock
├── README.md
├── telem.toml                         ← dogfooding
│
├── crates/
│   │
│   ├── telem-core/                    ← shared domain types, config, errors
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── config/
│   │       │   ├── mod.rs
│   │       │   ├── raw.rs
│   │       │   ├── validated.rs
│   │       │   └── error.rs
│   │       ├── domain/
│   │       │   ├── mod.rs
│   │       │   ├── action.rs
│   │       │   ├── workflow.rs
│   │       │   └── types.rs
│   │       └── assets/
│   │           └── telem.init.toml
│   │
│   ├── telem-daemon/                  ← long running background process
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── lib.rs
│   │       ├── server.rs              ← accepts client connections
│   │       ├── process/
│   │       │   ├── mod.rs
│   │       │   ├── runner.rs          ← spawns and manages processes
│   │       │   ├── watcher.rs         ← file watching
│   │       │   └── supervisor.rs      ← restarts, health checks
│   │       └── state/
│   │           ├── mod.rs
│   │           └── store.rs           ← in-memory state of running actions
│   │
│   ├── telem-client/                  ← library for talking to the daemon
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       └── client.rs              ← sends commands, receives responses
│   │
│   └── telem-cli/                     ← the telem binary the user runs
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           ├── cli.rs                 ← clap structs
│           └── commands/
│               ├── mod.rs
│               ├── run.rs
│               ├── start.rs
│               ├── stop.rs
│               ├── restart.rs
│               ├── status.rs
│               ├── logs.rs
│               ├── watch.rs
│               └── config.rs
│
└── tests/
    ├── fixtures/
    │   ├── valid/
    │   │   ├── minimal.toml
    │   │   ├── single_action.toml
    │   │   └── full_workflow.toml
    │   └── invalid/
    │       ├── empty_command.toml
    │       ├── unknown_action.toml
    │       └── missing_project.toml
    ├── config_test.rs
    └── integration_test.rs            ← spins up daemon, sends commands via client
