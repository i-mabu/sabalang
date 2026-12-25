// 📌 dry-run実行
// 💡 ready / message、commands、context_menus、
// prefix_commands、modals、schedules、reminders の順で実行し、
// Node.js実行系と同じアクション列を返す。
import {IrVm} from './vm.js';
import type {IrVmOptions} from './vm.js';
import type {Action, IrContext, IrProgram, Value} from './types.js';

/** dry-runで使う固定コンテキスト。 */
export function dryRunContext(): IrContext {
  return {
    bot: {ping: 0, uptime: 0},
    guild: {id: 'dry-run-guild'},
    member: {id: 'dry-run-member', mention: '@テスト'},
    author: {id: 'dry-run-member', mention: '@テスト'},
    message: {content: 'おはよう', author: {bot: false}},
    channel: {id: 'dry-run-channel'},
    target: {
      id: 'dry-run-target',
      name: 'テスト',
      display_name: 'テスト',
      content: '引用元',
    },
  };
}

/**
 * IRをdry-runで一通り実行し、アクション列を返す。
 * Discordへは接続せず、トークンも読まない。
 */
export function runDryRun(ir: IrProgram, options: IrVmOptions = {}): Action[] {
  const vm = new IrVm(ir, options);
  const ctx = dryRunContext();
  vm.runHandler('ready', ctx);
  vm.runHandler('message', ctx);
  for (const cmd of ir.commands ?? []) {
    const optionsForCommand: Record<string, Value> = {};
    for (const o of cmd.options ?? []) {
      if (o.required) optionsForCommand[o.name] = 'テスト';
    }
    vm.runCommand((cmd.path ?? [cmd.name]).join(' '), optionsForCommand, ctx);
  }
  for (const cmd of ir.context_menus ?? []) {
    vm.runContextMenu(cmd.name, ctx, cmd.kind ?? null);
  }
  for (const cmd of ir.prefix_commands ?? []) {
    const optionsForCommand: Record<string, Value> = {};
    for (const o of cmd.options ?? []) {
      if (o.required) optionsForCommand[o.name] = 'テスト';
    }
    vm.runPrefixCommand(cmd.name, optionsForCommand, ctx);
  }
  for (const modal of ir.modals ?? []) {
    const values: Record<string, Value> = {};
    for (const f of modal.fields ?? []) values[f.name] = 'テスト';
    vm.runModal(modal.id, values, ctx);
  }
  for (const sc of ir.schedules ?? []) {
    vm.runSchedule(sc.name, ctx);
  }
  for (const decl of ir.reminders ?? []) {
    vm.runReminder(
      decl.name,
      (decl.params ?? []).map(() => 'テスト'),
      ctx,
    );
  }
  return vm.actions;
}
