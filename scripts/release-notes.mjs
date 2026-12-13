// Prints the CHANGELOG.md section for a version (default: package.json version) and checks that
// package.json, Cargo.toml and the git tag agree. Used by the release workflow.
import { readFileSync } from 'node:fs';

const pkg = JSON.parse(readFileSync('package.json', 'utf8')).version;
const cargo = /^version\s*=\s*"([^"]+)"/m.exec(readFileSync('src-tauri/Cargo.toml', 'utf8'))?.[1];
const tag = (process.argv[2] ?? '').replace(/^refs\/tags\//, '').replace(/^v/, '');
const fail = (m) => { console.error(m); process.exit(1); };
if (pkg !== cargo) fail(`package.json ${pkg} != Cargo.toml ${cargo}`);
if (tag && tag !== pkg) fail(`tag v${tag} != package.json ${pkg}`);

const log = readFileSync('CHANGELOG.md', 'utf8');
const start = log.search(new RegExp(`^## \\[${pkg.replace(/\./g, '\\.')}\\]`, 'm'));
if (start < 0) fail(`CHANGELOG.md has no "## [${pkg}]" section`);
const rest = log.slice(start).split('\n');
const end = rest.findIndex((l, i) => i > 0 && l.startsWith('## '));
console.log(rest.slice(1, end < 0 ? undefined : end).join('\n').trim());
