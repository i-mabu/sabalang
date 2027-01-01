// 📌 dry-run実行
// 💡 ready → message → イベント系 → commands（任意オプションは
// 💡 null）→ context → prefix → button/select → modal →
// 💡 schedule → reminder の順で実行し、Node.js実行系・
// 💡 Python参照実装と同じアクション列を返す。
import {IrVm} from './vm.js';
import type {IrVmOptions} from './vm.js';
import type {Action, IrProgram} from './types.js';

export {dryRunContext} from './vm.js';

/**
 * IRをdry-runで一通り実行し、アクション列を返す。
 * Discordへは接続せず、トークンも読まない。
 */
export function runDryRun(
  ir: IrProgram,
  options: IrVmOptions = {},
): Action[] {
  return new IrVm(ir, options).runDryRun();
}
