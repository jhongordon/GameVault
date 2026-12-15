# GameVault

GameVault is a desktop gaming library and backlog management application designed to help users organize their game collections, track their gaming progress, and manage their backlogs. Built using React, TypeScript, and Tauri, GameVault aims to provide a centralized location for managing gaming libraries through a modern desktop interface.

## Project Objectives

- Create a centralized gaming library.
- Organize games into customizable collections.
- Track gaming progress and completion status.
- Manage games waiting to be played.
- Record playtime and personal ratings.
- Provide personalized game recommendations.
- Integrate with external gaming platforms and APIs.

## Planned Features

### Game Library Management
- Add and remove games.
- Store game titles, descriptions, covers, and genres.
- Organize games into collections.
- Track installed and uninstalled games.

### Backlog Management
- Track games that haven't been played.
- Manage currently playing games.
- Mark games as completed or abandoned.
- Record estimated and actual completion times.

### Gaming Statistics
- Track total games owned.
- Monitor completed games.
- Record playtime.
- Store personal game ratings.
- Visualize gaming statistics.

### Recommendation System
- Recommend games based on personal preferences.
- Filter games by genre and estimated completion time.
- Prioritize games based on backlog status and preferences.

## Technology Stack

| Technology | Purpose |
|---|---|
| React | User interface |
| TypeScript | Frontend development |
| Tauri 2 | Desktop application framework |
| Rust | Native application backend |
| SQLite | Local database |
| Vite | Frontend development and build tooling |
| Git | Version control |
| GitHub | Source code hosting and project management |

## Project Structure

```text
GameVault/
├── public/
├── src/
├── src-tauri/
├── package.json
├── package-lock.json
├── tsconfig.json
├── vite.config.ts
└── README.md
```

## Development Status

**Current Phase:** Initial Development

| Component | Status |
|---|---|
| Development environment | Complete |
| React and TypeScript setup | Complete |
| Tauri desktop configuration | Complete |
| GitHub repository | Complete |
| SQLite integration | Planned |
| Application UI | Planned |
| Game library functionality | Planned |
| Backlog management | Planned |
| Recommendation system | Planned |

## Getting Started

### Prerequisites

- Node.js
- npm
- Rust
- Microsoft C++ Build Tools (Windows)

### Installation

Clone the repository:

```bash
git clone https://github.com/jhongordon/GameVault.git
```

Navigate into the project:

```bash
cd GameVault
```

Install dependencies:

```bash
npm install
```

Run the desktop application in development mode:

```bash
npm run tauri dev
```

## Future Development

Future development will focus on implementing the database architecture, designing the desktop interface, developing game management functionality, and integrating external gaming services.

## License

MIT License