import { test, expect, Page } from "@playwright/test";

async function mockNative(page: Page, returning = false, bundled = false) {
  await page.addInitScript(({ returning, bundled }) => {
    let installation = { storage: returning ? "/home/deck/NEXT 27" : "", original: "", installer: "", game_iso: returning ? "/home/deck/NEXT 27/isos/game.iso" : "", game_version: "NEXT 27 v17.2", emulator: returning && !bundled ? "/home/deck/Applications/pcsx2-highmem.AppImage" : "", bundled_emulator: bundled, high_memory_confirmed: returning, bios: returning ? "/home/deck/NEXT 27/bios/rom.bin" : "", textures: returning ? "/home/deck/NEXT 27/textures" : "", setup_complete: returning };
    const calls: string[] = [];
    Object.assign(window, { __testCalls: calls, __TAURI_INTERNALS__: {
      transformCallback: () => 1,
      invoke: async (command: string, args: Record<string, unknown> = {}) => {
        calls.push(command);
        if (command === "load_installation") return { ...installation };
        if (command === "save_installation") {
          installation = args.installation as typeof installation;
          installation.textures ||= installation.storage + "/textures";
          return { ...installation };
        }
        if (command === "load_state") return { textures_path: installation.textures, initial_setup_done: returning, github_token: null, last_sync_commit: null, last_sync_timestamp: null, sync_disclaimer_acknowledged: true };
        if (command === "get_app_version") return "2.0.3";
        if (command === "check_git_installed") return true;
        if (command === "fetch_installer_data") return { error: "Offline test", data: null };
        if (command === "review_iso") return "Source and package validated.\nReplace DATA.DAT\nApproval token: fixture-token";
        if (command === "build_iso") {
          if (args.approval !== "fixture-token") throw Error("Invalid approval");
          installation.game_iso = installation.storage + "/isos/new-game.iso";
          return { ...installation };
        }
        if (command === "launch_emulator") throw Error("Test launch error: BIOS file missing");
        if (command === "plugin:event|listen") return 1;
        return null;
      },
    } });
  }, { returning, bundled });
}

test("new installation persists storage, reviews a package and registers its built ISO", async ({ page }) => {
  await mockNative(page); await page.goto("/");
  await expect(page.getByRole("heading", { name: "Setup · Storage" })).toBeVisible();
  await page.getByLabel("Installation directory", { exact: true }).fill("/run/media/deck/SD Card/NEXT 27");
  await page.getByRole("button", { name: "Save storage", exact: true }).click();
  await expect(page.getByText("Storage saved.", { exact: false })).toBeVisible();
  await page.getByRole("button", { name: "4. Create ISO", exact: true }).click();
  await page.getByLabel("Original NCAA Football 06 ISO", { exact: true }).fill("/games/original.iso");
  await page.getByLabel("NEXT 27 installation ZIP", { exact: true }).fill("/games/patch.zip");
  const build = page.getByRole("button", { name: "2. Approve review & create ISO", exact: true });
  await expect(build).toBeDisabled();
  await page.getByRole("button", { name: "1. Validate & review", exact: true }).click();
  await expect(page.getByText("Replace DATA.DAT", { exact: false })).toBeVisible();
  await expect(build).toBeEnabled(); await build.click();
  await expect(page.getByText("Registered ISO:", { exact: false })).toContainText("new-game.iso");
  await page.screenshot({ path: "test-results/setup-1280x800.png", fullPage: true });
});

test("returning user goes directly home and gets an actionable launch error offline", async ({ page }) => {
  await mockNative(page, true); await page.goto("/");
  await expect(page.getByRole("button", { name: "▶ Play NCAA NEXT 27", exact: true })).toBeEnabled();
  await expect(page.getByText("Setup saved", { exact: true })).toBeVisible();
  await page.screenshot({ path: "test-results/home-1280x800.png", fullPage: true });
  await page.getByRole("button", { name: "▶ Play NCAA NEXT 27", exact: true }).click();
  await expect(page.getByRole("alert")).toContainText("BIOS file missing");
  await expect(page.getByRole("button", { name: "Update textures", exact: true })).toBeEnabled();
  const calls = await page.evaluate(() => (window as unknown as { __testCalls: string[] }).__testCalls);
  expect(calls).toContain("launch_emulator");
  expect(calls).not.toContain("fetch_installer_data");
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBeTruthy();
});

test("changing reviewed input invalidates approval", async ({ page }) => {
  await mockNative(page, true); await page.goto("/");
  await page.getByRole("button", { name: "Rebuild / update ISO", exact: true }).click();
  await page.getByLabel("Original NCAA Football 06 ISO", { exact: true }).fill("/games/base.iso");
  await page.getByLabel("NEXT 27 installation ZIP", { exact: true }).fill("/games/patch.zip");
  await page.getByRole("button", { name: "1. Validate & review", exact: true }).click();
  const build = page.getByRole("button", { name: "2. Approve review & create ISO", exact: true });
  await expect(build).toBeEnabled();
  await page.getByLabel("NEXT 27 installation ZIP", { exact: true }).fill("/games/different.zip");
  await expect(build).toBeDisabled();
});

test("bundled emulator remains playable without a stored mount path", async ({ page }) => {
  await mockNative(page, true, true); await page.goto("/");
  await expect(page.getByText("Bundled Extended RAM", { exact: true })).toBeVisible();
  await expect(page.getByRole("button", { name: "▶ Play NCAA NEXT 27", exact: true })).toBeEnabled();
});

test("bundled setup can finish without browsing for an emulator", async ({ page }) => {
  await mockNative(page, true, true); await page.goto("/");
  await page.getByRole("button", { name: "Setup & storage", exact: true }).click();
  await page.getByRole("button", { name: "7. Play", exact: true }).click();
  const finish = page.getByRole("button", { name: "Finish setup & go home", exact: true });
  await expect(finish).toBeEnabled(); await finish.click();
  await expect(page.getByRole("button", { name: "▶ Play NCAA NEXT 27", exact: true })).toBeVisible();
});
