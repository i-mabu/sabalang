#!/usr/bin/env node
// 📌 TypeScript実行系のCLI入口
// 💡 使い方:
// 💡   node dist/cli.js bot.ir.json --dry-run
// 💡   DISCORD_TOKEN=... node dist/cli.js bot.ir.json
import {readFileSync} from 'node:fs';
import {runDiscord} from './discord.js';
import {runDryRun} from './dry-run.js';
import {parseIr} from './vm.js';

/** CLIを実行する。引数はIRファイルと任意の--dry-run。 */
export async function main(argv: string[]): Promise<void> {
  const irPath = argv[2];
  if (!irPath) {
    throw new Error('使い方: node dist/cli.js <bot.ir.json> [--dry-run]');
  }
  const ir = parseIr(JSON.parse(readFileSync(irPath, 'utf-8')) as unknown);
  const storePath = process.env['SABA_IR_STORE_PATH'] || null;
  const sharedStorePath =
    process.env['SABA_SHARED_STORE_PATH'] || null;
  if (argv.includes('--dry-run')) {
    const actions = runDryRun(ir, {storePath, sharedStorePath});
    // 💡 標準出力はUTF-8のJSON1行に固定する
    process.stdout.write(`${JSON.stringify(actions)}\n`, 'utf-8');
  } else {
    await runDiscord(ir, {storePath, sharedStorePath});
  }
}

main(process.argv).catch((e: unknown) => {
  console.error(e instanceof Error ? e.message : String(e));
  process.exitCode = 1;
});
