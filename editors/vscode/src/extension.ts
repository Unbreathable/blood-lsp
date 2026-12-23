import * as fs from "fs";
import * as os from "os";
import * as path from "path";
import * as vscode from "vscode";
import {
  Executable,
  LanguageClient,
  LanguageClientOptions,
  ServerOptions,
} from "vscode-languageclient/node";

type ServerMode = "hybrid" | "native";

let client: LanguageClient | undefined;
let outputChannel: vscode.OutputChannel;
let statusBarItem: vscode.StatusBarItem;
let activeModeLabel = "off";

export async function activate(context: vscode.ExtensionContext): Promise<void> {
  outputChannel = vscode.window.createOutputChannel("Blood Language Server");
  context.subscriptions.push(outputChannel);

  statusBarItem = vscode.window.createStatusBarItem(
    vscode.StatusBarAlignment.Left,
    100
  );
  statusBarItem.command = "blood.switchServerMode";
  statusBarItem.tooltip = "Blood Language Server — click to switch mode or restart";
  context.subscriptions.push(statusBarItem);

  context.subscriptions.push(
    vscode.commands.registerCommand("blood.restartServer", async () => {
      await stopClient();
      await startClient(context);
    }),
    vscode.commands.registerCommand("blood.switchServerMode", async () => {
      const cfg = vscode.workspace.getConfiguration("blood");
      const current = cfg.get<ServerMode>("server.mode", "hybrid");
      const picked = await vscode.window.showQuickPick(
        [
          {
            label: "hybrid",
            description:
              current === "hybrid" ? "(active) blood-lsp + native blood lsp" : "blood-lsp + native blood lsp",
          },
          {
            label: "native",
            description:
              current === "native" ? "(active) built-in `blood lsp` only" : "built-in `blood lsp` only",
          },
          {
            label: "restart",
            description: "Restart the active Blood language server",
          },
          {
            label: "output",
            description: "Open Blood Language Server output log",
          },
        ],
        { placeHolder: `Blood LSP (currently ${activeModeLabel})` }
      );
      if (!picked) {
        return;
      }
      if (picked.label === "output") {
        outputChannel.show(true);
        return;
      }
      if (picked.label === "hybrid" || picked.label === "native") {
        await cfg.update("server.mode", picked.label, vscode.ConfigurationTarget.Workspace);
      }
      await stopClient();
      await startClient(context);
    }),
    vscode.commands.registerCommand("blood.showOutput", () => {
      outputChannel.show(true);
    }),
    vscode.commands.registerCommand(
      "blood.runTest",
      (testName?: string, filePath?: string) => {
        const bloodBin = getBloodBin();
        const cwd = resolvePackageDir(filePath);
        const args = testName ? ["test", "-k", testName] : ["test"];
        runInTerminal("Blood Test", bloodBin, args, cwd);
      }
    ),
    vscode.commands.registerCommand("blood.runAllTests", () => {
      const bloodBin = getBloodBin();
      const cwd = resolvePackageDir(vscode.window.activeTextEditor?.document.uri.fsPath);
      runInTerminal("Blood Test", bloodBin, ["test"], cwd);
    }),
    vscode.commands.registerCommand("blood.runEntry", (filePath?: string) => {
      const bloodBin = getBloodBin();
      const target = filePath ?? vscode.window.activeTextEditor?.document.uri.fsPath;
      const cwd = resolvePackageDir(target);
      runInTerminal("Blood Run", bloodBin, ["run"], cwd);
    }),
    vscode.commands.registerCommand("blood.checkPackage", (filePath?: string) => {
      const bloodBin = getBloodBin();
      const target = filePath ?? vscode.window.activeTextEditor?.document.uri.fsPath;
      const cwd = resolvePackageDir(target);
      runInTerminal("Blood Check", bloodBin, ["check"], cwd);
    }),
    vscode.commands.registerCommand("blood.lintPackage", () => {
      const bloodBin = getBloodBin();
      const cwd = resolvePackageDir(vscode.window.activeTextEditor?.document.uri.fsPath);
      runInTerminal("Blood Lint", bloodBin, ["lint"], cwd);
    }),
    vscode.tasks.registerTaskProvider("blood", new BloodTaskProvider()),
    vscode.workspace.onDidChangeConfiguration(async (e) => {
      if (
        e.affectsConfiguration("blood.server") ||
        e.affectsConfiguration("blood.executablePath")
      ) {
        await stopClient();
        await startClient(context);
      }
    })
  );

  await startClient(context);
}

export async function deactivate(): Promise<void> {
  await stopClient();
}

async function startClient(context: vscode.ExtensionContext): Promise<void> {
  const cfg = vscode.workspace.getConfiguration("blood");
  const mode = cfg.get<ServerMode>("server.mode", "hybrid");
  const bloodBin = getBloodBin();
  const extraArgs = cfg.get<string[]>("server.extraArgs", []);

  const resolved = resolveServerExecutable(context, mode, bloodBin, extraArgs);
  if (!resolved) {
    activeModeLabel = "missing";
    statusBarItem.text = "$(warning) Blood LSP";
    statusBarItem.show();
    void vscode.window.showWarningMessage(
      "Neither `blood-lsp` nor `blood` was found on PATH. Install Blood or set `blood.server.path` / `blood.executablePath`."
    );
    return;
  }

  outputChannel.appendLine(
    `[blood] Starting ${resolved.label}: ${resolved.executable.command} ${(resolved.executable.args ?? []).join(" ")}`
  );

  const serverOptions: ServerOptions = {
    run: resolved.executable,
    debug: resolved.executable,
  };

  const clientOptions: LanguageClientOptions = {
    documentSelector: [{ scheme: "file", language: "blood" }],
    outputChannel,
    synchronize: {
      configurationSection: "blood",
      fileEvents: [
        vscode.workspace.createFileSystemWatcher("**/*.blood"),
        vscode.workspace.createFileSystemWatcher("**/package.blood"),
        vscode.workspace.createFileSystemWatcher("**/workspace.blood"),
      ],
    },
    initializationOptions: {
      blood: {
        executablePath: bloodBin,
        codeLens: {
          enable: cfg.get<boolean>("codeLens.enable", true),
        },
        inlayHints: {
          typeHints: cfg.get<boolean>("inlayHints.typeHints", true),
          parameterHints: cfg.get<boolean>("inlayHints.parameterHints", true),
        },
      },
    },
  };

  client = new LanguageClient(
    "blood",
    "Blood Language Server",
    serverOptions,
    clientOptions
  );

  try {
    await client.start();
    activeModeLabel = resolved.label;
    statusBarItem.text = `$(pulse) Blood (${resolved.label})`;
    statusBarItem.show();
  } catch (err) {
    activeModeLabel = "error";
    statusBarItem.text = "$(error) Blood LSP";
    statusBarItem.show();
    outputChannel.appendLine(`[blood] Failed to start LSP: ${String(err)}`);
    void vscode.window.showErrorMessage(
      `Failed to start Blood Language Server: ${String(err)}`
    );
  }
}

async function stopClient(): Promise<void> {
  if (client) {
    try {
      await client.stop();
    } catch {
      // Ignore shutdown errors
    }
    client = undefined;
  }
}

function getBloodBin(): string {
  const cfg = vscode.workspace.getConfiguration("blood");
  const configured = cfg.get<string>("executablePath", "blood").trim();
  if (configured && configured !== "blood") {
    return expandHome(configured);
  }
  const onPath = findOnPath("blood");
  if (onPath) {
    return onPath;
  }
  const defaultBlood = path.join(
    os.homedir(),
    ".blood",
    "bin",
    process.platform === "win32" ? "blood.exe" : "blood"
  );
  if (isExecutable(defaultBlood)) {
    return defaultBlood;
  }
  return "blood";
}

function resolveServerExecutable(
  context: vscode.ExtensionContext,
  mode: ServerMode,
  bloodBin: string,
  extraArgs: string[]
): { executable: Executable; label: string } | undefined {
  if (mode === "native") {
    const bin = isExecutable(bloodBin) ? bloodBin : findOnPath(bloodBin);
    if (!bin) {
      return undefined;
    }
    return {
      executable: {
        command: bin,
        args: ["lsp", ...extraArgs],
      },
      label: "native",
    };
  }

  // Hybrid mode: look for `blood-lsp` first, then gracefully fall back to native `blood lsp`.
  const cfg = vscode.workspace.getConfiguration("blood");
  const configuredPath = cfg.get<string>("server.path", "").trim();
  const exeName = process.platform === "win32" ? "blood-lsp.exe" : "blood-lsp";

  const candidates = [
    configuredPath ? expandHome(configuredPath) : "",
    path.join(context.extensionPath, "bin", exeName),
    findOnPath(exeName) ?? "",
    path.join(os.homedir(), ".blood", "bin", exeName),
    path.join(os.homedir(), ".cargo", "bin", exeName),
  ].filter(Boolean);

  for (const candidate of candidates) {
    if (isExecutable(candidate)) {
      const args = ["--blood-bin", bloodBin, ...extraArgs];
      return {
        executable: { command: candidate, args },
        label: "hybrid",
      };
    }
  }

  // Graceful fallback to native `blood lsp`
  const nativeBin = isExecutable(bloodBin) ? bloodBin : findOnPath(bloodBin);
  if (nativeBin) {
    outputChannel.appendLine(
      "[blood] `blood-lsp` binary not found; falling back to native `blood lsp`."
    );
    return {
      executable: { command: nativeBin, args: ["lsp", ...extraArgs] },
      label: "native fallback",
    };
  }

  return undefined;
}

function expandHome(p: string): string {
  if (p.startsWith("~/") || p === "~") {
    return path.join(os.homedir(), p.slice(1));
  }
  return p;
}

function isExecutable(p: string): boolean {
  try {
    fs.accessSync(p, fs.constants.X_OK);
    return fs.statSync(p).isFile();
  } catch {
    return false;
  }
}

function findOnPath(bin: string): string | undefined {
  if (path.isAbsolute(bin)) {
    return isExecutable(bin) ? bin : undefined;
  }
  const pathEnv = process.env.PATH ?? "";
  const exts =
    process.platform === "win32" ? [".exe", ".cmd", ".bat", ""] : [""];
  for (const dir of pathEnv.split(path.delimiter)) {
    if (!dir) {
      continue;
    }
    for (const ext of exts) {
      const full = path.join(dir, bin.endsWith(ext) ? bin : `${bin}${ext}`);
      if (isExecutable(full)) {
        return full;
      }
    }
  }
  return undefined;
}

function resolvePackageDir(filePath?: string): string {
  if (filePath) {
    let cur = path.dirname(filePath);
    for (let i = 0; i < 8; i++) {
      if (
        fs.existsSync(path.join(cur, "package.blood")) ||
        fs.existsSync(path.join(cur, "workspace.blood"))
      ) {
        return cur;
      }
      const parent = path.dirname(cur);
      if (parent === cur) {
        break;
      }
      cur = parent;
    }
    return path.dirname(filePath);
  }
  return vscode.workspace.workspaceFolders?.[0]?.uri.fsPath ?? os.homedir();
}

function runInTerminal(
  name: string,
  bin: string,
  args: string[],
  cwd: string
): void {
  const existing = vscode.window.terminals.find((t) => t.name === name);
  const term = existing ?? vscode.window.createTerminal({ name, cwd });
  term.show(true);
  const cmdLine = [bin, ...args]
    .map((a) => (/\s/.test(a) ? JSON.stringify(a) : a))
    .join(" ");
  term.sendText(cmdLine);
}

class BloodTaskProvider implements vscode.TaskProvider {
  provideTasks(): vscode.Task[] {
    const bloodBin = getBloodBin();
    const commands: Array<[string, string[]]> = [
      ["check", ["check"]],
      ["test", ["test"]],
      ["build", ["build"]],
      ["run", ["run"]],
      ["lint", ["lint"]],
    ];

    return commands.map(([name, args]) => {
      const task = new vscode.Task(
        { type: "blood", command: name },
        vscode.TaskScope.Workspace,
        `blood ${name}`,
        "blood",
        new vscode.ShellExecution(bloodBin, args)
      );
      if (name === "build" || name === "check") {
        task.group = vscode.TaskGroup.Build;
      } else if (name === "test") {
        task.group = vscode.TaskGroup.Test;
      }
      return task;
    });
  }

  resolveTask(task: vscode.Task): vscode.Task | undefined {
    const def = task.definition as { command?: string; args?: string[] };
    if (!def.command) {
      return undefined;
    }
    const bloodBin = getBloodBin();
    const args = [def.command, ...(def.args ?? [])];
    return new vscode.Task(
      def as vscode.TaskDefinition,
      task.scope ?? vscode.TaskScope.Workspace,
      task.name,
      "blood",
      new vscode.ShellExecution(bloodBin, args)
    );
  }
}
