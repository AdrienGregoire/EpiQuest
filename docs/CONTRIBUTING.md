# How to contribute

Thanks for your interest in contributing to this project. This guide explains how to prepare a change and submit it for review.

## Before you start

- Read the project overview to understand what is implemented and what is still planned.
- Check existing issues and pull requests so effort is not duplicated.
- For large changes or changes to product behaviour, discuss the approach with the maintainers before starting implementation.
- Be respectful and constructive in discussions and reviews; see the [Code of Conduct](CODE_OF_CONDUCT.md).

## Create your change

1. Fork the repository, or create a feature branch from `develop`.
2. Keep the change focused. Follow the patterns and naming used by nearby code.
3. Add or update tests when behaviour changes. Update documentation when commands, API behaviour, or project scope changes.
4. Run the relevant checks before opening a pull request.
5. Wait for review and respond to feedback. The maintainers may request changes or ask questions before merging.

## Commit messages

Use a short, descriptive subject that says what the commit changes using the [conventional commits](https://www.conventionalcommits.org/) style.

```text
feat(api): add campaign invite endpoint
```

Prefer one logical change per commit.

## Open a pull request

- Target `develop` for normal feature, fix, and documentation changes. Pull requests into `main` must come from `develop`.
- Give the pull request a clear title and explain the problem, the solution, and any relevant issue.
- List the checks you ran and their results. If a relevant check could not be run, say why.
- Call out API changes, database migrations, or compatibility implications.
- Keep the pull request focused and respond to review feedback.
