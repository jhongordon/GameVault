# GameVault - AI Development Instructions

## 1. Project Overview

GameVault is a Windows desktop application designed to manage gaming libraries, track gaming progress, organize backlogs, and provide personalized game recommendations.

The goal is to develop a polished, reliable, and user-friendly desktop application suitable for a professional software engineering portfolio.

Prioritize maintainability, modularity, performance, and a clean user experience.

## 2. Technology Stack

The project uses the following technologies:

- React: Frontend user interface.
- TypeScript: Frontend programming language.
- Tauri 2: Desktop application framework.
- Rust: Native backend functionality.
- SQLite: Local database.
- Vite: Frontend development and build tooling.
- Git: Version control.
- GitHub: Source code hosting and project management.

Do not introduce alternative frameworks or technologies without explaining the benefits and obtaining approval.

## 3. Development Principles

Follow these principles when developing GameVault:

- Write clean, readable, maintainable code.
- Use modular and reusable components.
- Follow established React and TypeScript conventions.
- Avoid unnecessary dependencies.
- Keep frontend, backend, and database responsibilities separated.
- Use meaningful variable, function, and component names.
- Handle errors appropriately.
- Avoid duplicating existing functionality.
- Prefer simple, maintainable solutions over unnecessary complexity.

## 4. Frontend Guidelines

- Use React functional components and hooks.
- Use TypeScript for all new frontend code.
- Define appropriate interfaces and types.
- Keep components small and reusable.
- Separate application logic from presentation where practical.
- Maintain consistent styling across the application.
- Build a responsive desktop interface.
- Follow accessibility best practices.

## 5. Backend Guidelines

- Use Tauri 2 and Rust for native desktop functionality.
- Keep backend functionality separate from frontend presentation.
- Use appropriate error handling.
- Validate data received from the frontend.
- Avoid unnecessary exposure of filesystem or operating system functionality.
- Follow Tauri security and permission best practices.

## 6. Database Guidelines

SQLite will be used for persistent local storage.

Database development should follow these principles:

- Use a structured relational database.
- Design tables with appropriate primary and foreign keys.
- Maintain data integrity through constraints.
- Use parameterized queries.
- Avoid duplicating stored information unnecessarily.
- Handle database errors appropriately.
- Plan database migrations when the schema changes.
- Keep database operations separate from UI components.

Do not introduce database functionality until the SQLite integration has been properly configured.

## 7. Codex Working Guidelines

When working on GameVault:

1. Examine the existing project structure before making changes.
2. Understand existing code before modifying it.
3. Explain the intended approach for significant features.
4. Break large tasks into smaller implementation steps.
5. Avoid modifying unrelated files.
6. Explain significant code changes.
7. Identify any new dependencies and explain why they are needed.
8. Run appropriate tests and build checks after making changes.
9. Report errors and incomplete functionality honestly.
10. Do not claim a feature is complete without verifying it.

Do not overwrite existing functionality without reviewing its purpose and dependencies.

Ask for approval before introducing major architectural changes or destructive operations.

## 8. Git and GitHub Guidelines

- Use meaningful commit messages.
- Keep commits focused on individual features or fixes.
- Avoid committing generated files and build artifacts.
- Never commit API keys, passwords, tokens, or other secrets.
- Keep the main branch stable.
- Use feature branches for substantial development tasks.
- Update documentation when significant functionality changes.

Do not automatically commit or push changes without explicit approval.

## 9. Testing and Quality Assurance

Before considering a feature complete:

- Verify that the implementation works.
- Check for TypeScript errors.
- Check for compilation errors.
- Test relevant functionality.
- Verify that existing functionality remains intact.
- Document known limitations.

Use the project's existing scripts and testing tools where available.

## 10. Current Development Priorities

Development should generally follow this order:

1. Establish the development environment.
2. Configure project documentation and version control.
3. Establish application architecture.
4. Configure SQLite and database structure.
5. Design the application interface.
6. Implement game library management.
7. Implement backlog management.
8. Implement gaming statistics.
9. Integrate external gaming APIs.
10. Develop personalized recommendations.

Do not skip foundational work to implement advanced features prematurely.

## 11. Communication

When responding to development requests:

- Explain technical decisions when relevant.
- Identify files created or modified.
- Explain new dependencies.
- Highlight potential problems.
- Provide clear testing instructions.
- Distinguish completed functionality from planned functionality.

The developer is actively learning software engineering. Favor explanations that help build understanding rather than providing unexplained code changes.