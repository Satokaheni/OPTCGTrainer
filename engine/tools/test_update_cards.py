"""The shell side of the sim import. Nothing here starts a sim or builds anything: the scripts are run with a
stand-in pgrep and dotnet that record whether they were called. The real run is the import itself."""
import os
import shutil
import signal
import subprocess
from pathlib import Path

import pytest

SCRIPTS = Path(os.environ.get("OPTCG_SCRIPTS_DIR", Path(__file__).resolve().parents[2] / "scripts"))
REPO = SCRIPTS.parent


@pytest.fixture
def shims(tmp_path):
    """A bin folder whose pgrep answers FAKE_PGREP_EXIT and whose dotnet only leaves a marker."""
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    (bin_dir / "pgrep").write_text("#!/bin/sh\nexit ${FAKE_PGREP_EXIT:-1}\n")
    (bin_dir / "dotnet").write_text(f"#!/bin/sh\ntouch '{tmp_path}/dotnet-called'\nexit 1\n")
    for f in bin_dir.iterdir():
        f.chmod(0o755)
    return tmp_path


def run(script, shims, *args, pgrep_exit=1, **env):
    home = shims / "home"
    home.mkdir(exist_ok=True)
    full = {"PATH": f"{shims / 'bin'}:/usr/bin:/bin", "HOME": str(home), "FAKE_PGREP_EXIT": str(pgrep_exit), **env}
    return subprocess.run([str(SCRIPTS / script), *args], env=full, capture_output=True, text=True, timeout=60)


def test_update_cards_refuses_while_a_sim_runs(shims):
    out = run("update_cards.sh", shims, "1.46a", pgrep_exit=0)

    assert out.returncode != 0
    assert "OPTCGSim process is running" in out.stderr
    assert not (shims / "dotnet-called").exists()


def test_update_cards_names_the_missing_download(shims):
    out = run("update_cards.sh", shims, "9.99z")

    assert out.returncode != 0
    assert str(shims / "home" / "Downloads" / "9.99z_Mac" / "OPTCGSim.app") in out.stderr
    assert not (shims / "dotnet-called").exists()
    assert not (REPO / "sim" / "9.99z").exists()


BAD_VERSIONS = ["", ".", "./", "..", "../escape", "../1.46a", "/", "1.", ".46", "1", "x", "1.46A", "1.46ab", "1.46a/x",
                "1.46a/..", " 1.46a", "1.46a ", "1.46a\n", "1.45b-x", "1.4.6", "OPTCGSim.app", "1.46\u0663a"]


@pytest.mark.parametrize("args", [(), ("1.46a", "extra")] + [(v,) for v in BAD_VERSIONS])
def test_update_cards_wants_one_plain_version(shims, args):
    out = run("update_cards.sh", shims, *args)

    assert out.returncode != 0
    assert "usage: scripts/update_cards.sh <version>" in out.stderr
    assert not (shims / "dotnet-called").exists()


def config(shims, **env):
    out = run("make_sim_copy.sh", shims, "--print-config", **env)
    assert out.returncode == 0, out.stderr
    return dict(line.split("=", 1) for line in out.stdout.splitlines())


def test_a_version_alone_takes_that_versions_download(shims):
    got = config(shims, OPTCG_SIM_VERSION="1.46a")

    assert got["ORIG_APP"] == f"{shims / 'home'}/Downloads/1.46a_Mac/OPTCGSim.app"


def test_make_sim_copy_defaults_are_unchanged(shims):
    home = shims / "home"

    assert config(shims) == {
        "ORIG_APP": f"{home}/Downloads/1.45b_Mac/OPTCGSim.app",
        "SIM_APP": f"{REPO}/sim/OPTCGSim.app",
        "BUNDLE_ID": "com.Batsu.OPTCGSim.ai",
        "DATA_DIR": f"{home}/Library/Application Support/com.Batsu.OPTCGSim.ai",
        "CARD_DATABASE_STEP": "run",
    }
    assert not (shims / "dotnet-called").exists()


@pytest.mark.parametrize("version", ["1.46a", "1.45b", "1.46", "10.2z"])
def test_make_sim_copy_derives_the_copy_from_one_version(shims, version):
    got = config(shims, OPTCG_SIM_VERSION=version)

    assert got["CARD_DATABASE_STEP"] == "skip"
    assert got["SIM_APP"] == f"{REPO}/sim/{version}/OPTCGSim.app"
    assert got["BUNDLE_ID"] == f"com.Batsu.OPTCGSim.ai-{version}"
    assert got["DATA_DIR"] == f"{shims / 'home'}/Library/Application Support/com.Batsu.OPTCGSim.ai-{version}"


FAKE_DOTNET = """#!/bin/sh
echo "dotnet $*" >> "$STATE/calls"
echo "$OPTCG_ORIG_APP" >> "$STATE/built-against"
if [ "$1" = build ]; then
  d="$2/bin/Release"; mkdir -p "$d/netstandard2.1" "$d/net10.0"
  echo bridge > "$d/netstandard2.1/OptcgBridge.dll"; echo patcher > "$d/net10.0/Patcher.dll"; exit 0
fi
if [ "$2" = patch ]; then
  [ -n "$PATCH_FAILS" ] && exit 1
  echo patched > "$6"
fi
exit 0
"""
FAKE_CODESIGN = """#!/bin/sh
echo "codesign $*" >> "$STATE/calls"
[ -n "$SIGN_FAILS" ] && exit 1
exit 0
"""
FAKE_PGREP = """#!/bin/sh
n=$(cat "$STATE/pgreps" 2>/dev/null || echo 0); n=$((n + 1)); echo $n > "$STATE/pgreps"
[ "$n" -ge "${PGREP_BUSY_FROM:-999}" ] && exit 0
exit 1
"""
# The sim stand-in. MODE says what it does to its update folder and logs; it dumps both files at once.
FAKE_SIM = """#!/bin/bash
touch "$STATE/sim-started"; echo $$ > "$STATE/sim.pid"
while [ $# -gt 0 ]; do
  case $1 in -logFile) L=$2; shift;; -optcgDumpCards) C=$2; shift;; -optcgDumpRules) R=$2; shift;; esac
  shift
done
UD="$HOME/Library/Application Support/com.Batsu.OPTCGSim.ai-9.9z/9.9z"
echo boot > "$L"
case "$MODE" in
  adds) mkdir -p "$UD"; echo new > "$UD/new.json";;
  rewrites) echo changed >> "$UD/old.json";;
  empty) echo "[optcg] rules: formats is empty" >> "$L";;
esac
if [ "$MODE" != empty ]; then echo card > "$C"; echo '{}' > "$R"; fi
while :; do /bin/sleep 0.2; done
"""
# Stands in for mv and rm. FAULT is "<point>:<kind>", fired once: point is aside (the old copy moved out of the
# way), place (the new copy moved in) or delete-old (the old copy removed); kind is fail (the step does nothing and
# fails) or a signal name (the step happens, then the script gets that signal before its next command).
FAKE_MV_RM = """#!/bin/bash
point=
case "${0##*/}" in
  mv) for a in "$@"; do case "$a" in */.stage-*) point=place;; esac; done
      case "${@: -1}" in */.old-*) point=aside;; esac;;
  rm) for a in "$@"; do case "$a" in */.old-*) point=delete-old;; esac; done;;
esac
if [ -n "$point" ] && [ "${FAULT%%:*}" = "$point" ] && [ ! -e "$STATE/fired" ]; then
  touch "$STATE/fired"
  kind="${FAULT##*:}"
  [ "$kind" = fail ] && { echo "${0##*/}: injected failure" >&2; exit 1; }
  /bin/"${0##*/}" "$@"; status=$?
  kill -s "$kind" "$PPID"
  [ "$kind" = INT ] && kill -s INT $$  # Ctrl-C reaches the running command too, and bash only acts on it then
  sleep 0.2
  exit $status
fi
exec /bin/"${0##*/}" "$@"
"""
PLIST = (
    '<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict><key>CFBundleIdentifier</key>'
    "<string>com.Batsu.OPTCGSim</string></dict></plist>"
)
VERSION = "9.9z"
SECOND_BUNDLE = f"com.Batsu.OPTCGSim.ai-{VERSION}"


class World:
    """A repo copy, a home with a stand-in download of sim 9.9z, and stand-in dotnet, codesign, pgrep and sim,
    all under tmp_path. The scripts run here can never reach the real repo, home or sim."""

    def __init__(self, root):
        self.root = root
        self.repo, self.home, self.state, self.tmp = root / "repo", root / "home", root / "state", root / "tmp"
        for d in (self.repo / "decks", self.home, self.state, self.tmp, root / "bin"):
            d.mkdir(parents=True)
        shutil.copytree(SCRIPTS, self.repo / "scripts")
        (self.repo / "decks" / "a.txt").write_text("deck\n")
        self.orig = self.make_download(self.home / "Downloads" / "9.9z_Mac" / "OPTCGSim.app")
        for name, body in (("dotnet", FAKE_DOTNET), ("codesign", FAKE_CODESIGN), ("pgrep", FAKE_PGREP),
                           ("mv", FAKE_MV_RM), ("rm", FAKE_MV_RM)):
            (root / "bin" / name).write_text(body)
            (root / "bin" / name).chmod(0o755)

    def make_download(self, app):
        contents = app / "Contents"
        (contents / "Resources" / "Data" / "Managed").mkdir(parents=True)
        (contents / "MacOS").mkdir()
        (contents / "Resources" / "Data" / "Managed" / "Assembly-CSharp.dll").write_text("original\n")
        (contents / "Info.plist").write_text(PLIST)
        (contents / "MacOS" / "OPTCGSim").write_text(FAKE_SIM)
        (contents / "MacOS" / "OPTCGSim").chmod(0o755)
        return app

    def second_copy_env(self, **more):
        return {"OPTCG_ORIG_APP": str(self.orig), "OPTCG_SIM_VERSION": VERSION, **more}

    def run(self, script, *args, **env):
        full = {"PATH": f"{self.root / 'bin'}:/usr/bin:/bin", "HOME": str(self.home), "TMPDIR": f"{self.tmp}/",
                "STATE": str(self.state), "MODE": "ok", **env}
        return subprocess.run([str(self.repo / "scripts" / script), *args], env=full, cwd=self.root,
                              capture_output=True, text=True, timeout=120)

    def dotnet_was_called(self):
        return (self.state / "calls").exists()

    def sim_was_started(self):
        return (self.state / "sim-started").exists()

    def update_folder(self):
        return self.home / "Library" / "Application Support" / SECOND_BUNDLE / "9.9z"

    def stop_stray_sim(self):
        pid = self.state / "sim.pid"
        if pid.exists():
            try:
                os.kill(int(pid.read_text()), signal.SIGKILL)
            except (ProcessLookupError, ValueError):
                pass


@pytest.fixture
def world(tmp_path):
    w = World(tmp_path)
    yield w
    w.stop_stray_sim()


def test_a_version_alone_builds_the_bridge_against_that_versions_download(world):
    out = world.run("make_sim_copy.sh", OPTCG_SIM_VERSION=VERSION)

    assert out.returncode == 0, out.stderr
    assert set((world.state / "built-against").read_text().split()) == {str(world.orig)}


def put_old_copy(app):
    (app / "Contents").mkdir(parents=True)
    (app / "old-marker").write_text("old")


@pytest.mark.parametrize("version", ["", "1.", "1.46A", "1.46ab", "../x", "../sim", ".", "OPTCGSim.app", "1.46a/..", "1.46a\n",
                                     "1.4.6", "1.46a-x", " 1.46a", "1.46\u0663a"])
def test_make_sim_copy_refuses_a_version_that_is_not_one_and_changes_nothing(world, version):
    put_old_copy(world.repo / "sim" / "OPTCGSim.app")

    out = world.run("make_sim_copy.sh", OPTCG_ORIG_APP=str(world.orig), OPTCG_SIM_VERSION=version)

    assert out.returncode != 0
    assert "OPTCG_SIM_VERSION" in out.stderr and "1.46a" in out.stderr
    assert (world.repo / "sim" / "OPTCGSim.app" / "old-marker").read_text() == "old"
    assert sorted(p.name for p in (world.repo / "sim").iterdir()) == ["OPTCGSim.app"]
    assert not world.dotnet_was_called()


def set_bundle_id(app, bundle_id):
    (app / "Contents" / "Info.plist").write_text(PLIST.replace("com.Batsu.OPTCGSim<", f"{bundle_id}<"))


@pytest.mark.parametrize("case", ["the training copy", "a copy for a version", "a different app", "no Info.plist", "an unreadable Info.plist"])
@pytest.mark.parametrize("how", ["named", "default"])
def test_make_sim_copy_refuses_an_original_that_is_not_the_download_before_it_builds_or_deletes(world, case, how):
    orig = world.orig if how == "named" else world.make_download(world.home / "Downloads" / "1.45b_Mac" / "OPTCGSim.app")
    put_old_copy(world.repo / "sim" / "OPTCGSim.app")
    put_old_copy(world.repo / "sim" / VERSION / "OPTCGSim.app")
    plist = orig / "Contents" / "Info.plist"
    {"the training copy": lambda: set_bundle_id(orig, "com.Batsu.OPTCGSim.ai"),
     "a copy for a version": lambda: set_bundle_id(orig, SECOND_BUNDLE),
     "a different app": lambda: set_bundle_id(orig, "com.example.Other"),
     "no Info.plist": plist.unlink,
     "an unreadable Info.plist": lambda: plist.write_text("not a plist")}[case]()
    env = {"OPTCG_ORIG_APP": str(orig)} if how == "named" else {}
    which = {"OPTCG_SIM_VERSION": VERSION} if how == "named" else {}

    out = world.run("make_sim_copy.sh", **env, **which)

    assert out.returncode != 0
    assert "original" in out.stderr and "com.Batsu.OPTCGSim" in out.stderr
    assert (orig / "Contents" / "Resources" / "Data" / "Managed" / "Assembly-CSharp.dll").read_text() == "original\n"
    assert (world.repo / "sim" / "OPTCGSim.app" / "old-marker").read_text() == "old"
    assert (world.repo / "sim" / VERSION / "OPTCGSim.app" / "old-marker").read_text() == "old"
    assert not world.dotnet_was_called()


@pytest.mark.parametrize("fail", ["PATCH_FAILS", "SIGN_FAILS"])
@pytest.mark.parametrize("place", ["second", "default"])
@pytest.mark.parametrize("had_old", [True, False])
def test_a_failed_copy_leaves_the_old_copy_or_none_and_nothing_beside_it(world, fail, place, had_old):
    if place == "default":
        target, env = world.repo / "sim" / "OPTCGSim.app", {"OPTCG_ORIG_APP": str(world.orig)}
    else:
        target, env = world.repo / "sim" / "9.9z" / "OPTCGSim.app", world.second_copy_env()
    if had_old:
        put_old_copy(target)

    out = world.run("make_sim_copy.sh", **env, **{fail: "1"})

    assert out.returncode != 0
    beside = sorted(p.name for p in target.parent.iterdir()) if target.parent.exists() else []
    assert beside == ([target.name] if had_old else [])
    if had_old:
        assert (target / "old-marker").read_text() == "old"


def target_for(world, place):
    if place == "default":
        return world.repo / "sim" / "OPTCGSim.app", {"OPTCG_ORIG_APP": str(world.orig)}
    return world.repo / "sim" / VERSION / "OPTCGSim.app", world.second_copy_env()


def beside(target):
    return sorted(p.name for p in target.parent.iterdir()) if target.parent.exists() else []


def is_old(target):
    return (target / "old-marker").is_file() and (target / "Contents").is_dir()


def is_new(target):
    dll = target / "Contents" / "Resources" / "Data" / "Managed" / "Assembly-CSharp.dll"
    return dll.is_file() and dll.read_text() == "patched\n" and not (target / "old-marker").exists()


# fault -> (had an old copy, the copy that must be in place afterwards). A step that failed leaves the copy as it
# was; a step that happened and was then stopped is undone while the old copy still exists, and finished once the
# new copy is in place. The old copy is never gone before the new one is whole.
SWAP_FAULTS = {
    "aside:fail": (True, "old"), "aside:TERM": (True, "old"), "aside:INT": (True, "old"), "aside:HUP": (True, "old"),
    "place:fail": (True, "old"), "place:TERM": (True, "new"), "place:INT": (True, "new"), "place:HUP": (True, "new"),
    "delete-old:TERM": (True, "new"), "delete-old:INT": (True, "new"),
}


@pytest.mark.parametrize("place", ["second", "default"])
@pytest.mark.parametrize("fault", list(SWAP_FAULTS))
def test_a_failure_or_signal_at_each_step_of_the_swap_leaves_one_whole_copy_and_nothing_beside_it(world, place, fault):
    target, env = target_for(world, place)
    put_old_copy(target)

    out = world.run("make_sim_copy.sh", **env, FAULT=fault)

    assert (world.state / "fired").exists(), "the fault was never reached: " + out.stderr
    assert out.returncode != 0
    assert beside(target) == [target.name]
    assert (is_old if SWAP_FAULTS[fault][1] == "old" else is_new)(target)


@pytest.mark.parametrize("place", ["second", "default"])
@pytest.mark.parametrize("fault, kept", [("place:fail", "none"), ("place:TERM", "new")])
def test_a_stop_while_the_new_copy_goes_into_an_empty_place_leaves_it_whole_or_absent(world, place, fault, kept):
    target, env = target_for(world, place)

    out = world.run("make_sim_copy.sh", **env, FAULT=fault)

    assert (world.state / "fired").exists()
    assert out.returncode != 0
    assert beside(target) == ([target.name] if kept == "new" else [])
    if kept == "new":
        assert is_new(target)


@pytest.mark.parametrize("place", ["second", "default"])
def test_an_old_copy_that_cannot_be_deleted_is_left_beside_the_new_one_and_cleared_once_it_can(world, place):
    target, env = target_for(world, place)
    put_old_copy(target)
    old = target.parent / f".old-{target.name}"
    subprocess.run(["chflags", "uchg", str(target / "old-marker")], check=True)
    try:
        first = world.run("make_sim_copy.sh", **env)

        assert first.returncode == 0, first.stderr
        assert "warning" in first.stderr and str(old) in first.stderr
        assert is_new(target)
        assert beside(target) == [old.name, target.name]

        calls = (world.state / "calls").read_text()
        stuck = world.run("make_sim_copy.sh", **env)

        assert stuck.returncode != 0
        assert str(old) in stuck.stderr
        assert is_new(target) and old.exists()
        assert (world.state / "calls").read_text() == calls, "it built before settling the leftover"
    finally:
        subprocess.run(["chflags", "-R", "nouchg", str(old)], check=False)

    third = world.run("make_sim_copy.sh", **env)

    assert third.returncode == 0, third.stderr
    assert beside(target) == [target.name]
    assert is_new(target)


def leave_a_killed_run(target, leftover):
    """What a run killed with kill -9 leaves in the folder, as each step of the swap would."""
    if leftover == "the old copy moved aside, the place empty":
        put_old_copy(target.parent / f".old-{target.name}")
    elif leftover == "the new copy in place, the old one half deleted":
        (target / "Contents").mkdir(parents=True)
        (target / "complete-marker").write_text("complete")
        (target.parent / f".old-{target.name}" / "Contents").mkdir(parents=True)
    elif leftover == "a half made stage":
        put_old_copy(target)
        (target.parent / f".stage-12345-{target.name}" / "Contents").mkdir(parents=True)


LEFTOVERS = ["the old copy moved aside, the place empty", "the new copy in place, the old one half deleted", "a half made stage"]
KEPT_BY_A_FAILED_RUN = {LEFTOVERS[0]: "old-marker", LEFTOVERS[1]: "complete-marker", LEFTOVERS[2]: "old-marker"}


@pytest.mark.parametrize("place", ["second", "default"])
@pytest.mark.parametrize("leftover", LEFTOVERS)
@pytest.mark.parametrize("fail", [None, "PATCH_FAILS"])
def test_what_a_killed_run_left_is_settled_at_the_next_start(world, place, leftover, fail):
    target, env = target_for(world, place)
    leave_a_killed_run(target, leftover)

    out = world.run("make_sim_copy.sh", **env, **({fail: "1"} if fail else {}))

    assert beside(target) == [target.name]
    if fail:
        assert out.returncode != 0
        assert (target / KEPT_BY_A_FAILED_RUN[leftover]).is_file()
    else:
        assert out.returncode == 0, out.stderr
        assert is_new(target)


@pytest.mark.parametrize("place", ["second", "default"])
def test_a_good_copy_replaces_the_old_one_and_leaves_nothing_beside_it(world, place):
    if place == "default":
        target, env, bundle = world.repo / "sim" / "OPTCGSim.app", {"OPTCG_ORIG_APP": str(world.orig)}, "com.Batsu.OPTCGSim.ai"
    else:
        target, env, bundle = world.repo / "sim" / "9.9z" / "OPTCGSim.app", world.second_copy_env(), SECOND_BUNDLE
    put_old_copy(target)

    out = world.run("make_sim_copy.sh", **env)

    assert out.returncode == 0, out.stderr
    assert sorted(p.name for p in target.parent.iterdir()) == [target.name]
    assert not (target / "old-marker").exists()
    managed = target / "Contents" / "Resources" / "Data" / "Managed"
    assert (managed / "Assembly-CSharp.dll").read_text() == "patched\n"
    assert (managed / "OptcgBridge.dll").read_text() == "bridge\n"
    got = subprocess.run(["plutil", "-extract", "CFBundleIdentifier", "raw", "-o", "-", str(target / "Contents" / "Info.plist")],
                         capture_output=True, text=True)
    assert got.stdout.strip() == bundle
    assert (world.home / "Library" / "Application Support" / bundle / "a.txt").exists()


def import_sim(world, mode="ok", **env):
    return world.run("update_cards.sh", "9.9z", MODE=mode, **env)


def test_update_cards_looks_again_for_a_running_sim_right_before_the_dump(world):
    out = import_sim(world, PGREP_BUSY_FROM="2")

    assert out.returncode != 0
    assert "OPTCGSim process is running" in out.stderr
    assert not world.sim_was_started()
    assert out.stdout == ""


@pytest.mark.parametrize("mode, before, warns", [
    ("ok", "old", True),
    ("ok", None, True),
    ("rewrites", "old", False),
    ("adds", None, False),
    ("adds", "old", False),
])
def test_update_cards_warns_when_the_update_folder_gained_nothing_in_this_run(world, mode, before, warns):
    if before:
        world.update_folder().mkdir(parents=True)
        (world.update_folder() / "old.json").write_text("before\n")

    out = import_sim(world, mode)

    assert out.returncode == 0, out.stderr
    assert ("warning:" in out.stderr) == warns
    if warns and before:
        assert "may be offline" in out.stderr and "nothing new" in out.stderr
    assert Path(out.stdout.strip()).is_dir()


def test_update_cards_fails_when_the_rules_dump_says_a_part_is_empty(world):
    out = import_sim(world, "empty")

    assert out.returncode == 1
    assert "[optcg] rules: formats is empty" in out.stderr
    assert out.stdout == ""


STAND_IN_GAME = """using System; using System.Collections.Generic; using System.Linq;
namespace UnityEngine {
  public class Object { public static void DontDestroyOnLoad(object o) {} public static void Destroy(object o) {} public static T FindAnyObjectByType<T>() where T : class => null; }
  public class Component : Object {}
  public class MonoBehaviour : Component {}
  public class GameObject : Object {
    public static object Logic;
    public GameObject(string n) {}
    public static GameObject Find(string n) => Logic == null ? null : new GameObject(n);
    public T AddComponent<T>() where T : new() => new T();
    public T GetComponent<T>() where T : class => Logic as T;
  }
  public static class PlayerPrefs { public static void SetInt(string k, int v) {} }
  public static class Debug { public static void Log(object o) => Console.WriteLine(o); public static void LogError(object o) => Console.WriteLine(o); }
  public static class JsonUtility { public static string ToJson(object o) => Newtonsoft.Json.JsonConvert.SerializeObject(o); }
}
public enum MultiplayerStyle { Unlimited, Private, Western }
public enum CardType { Leader, Character, Event }
public enum CardCategory { A = 1, BlackbeardPirates = 28 }
public class CardDefinition { public string cardID, characterName; public CardType cardType; public int cardCost; }
public class ScriptableCardObject { public CardDefinition cardDefinition; }
public class ScriptableCardSetObject { public int blockNumber; }
public class ScriptableFormatObject { public string formatName; }
public class CardDatabaseScript {
  public static CardDatabaseScript Instance;
  public Dictionary<string, ScriptableCardObject> dict_Cards = new();
  public Dictionary<string, ScriptableCardSetObject> dict_Sets = new();
}
public class GameplayLogicScript {
  public List<ScriptableFormatObject> Formats = new() { new ScriptableFormatObject { formatName = "Western" } };
  public MultiplayerStyle eMultiStyle = MultiplayerStyle.Unlimited;
  public bool NoLimitNone, RefuseNone;
  private bool CardHasNoDeckLimit(string id) => !NoLimitNone && id == "OP01-075";
  private bool CardIsValidForLeader(string leader, CardDefinition c) =>
    RefuseNone || eMultiStyle == MultiplayerStyle.Unlimited || !(leader == "Silvers Rayleigh[OP12-001]" && c.cardCost >= 5);
}
namespace OptcgBridge { public class BridgeBehaviour : UnityEngine.MonoBehaviour { public BridgeArgs Args; } }
static class Program {
  static void Main(string[] args) {
    foreach (var empty in new[] { "none", "formats", "blocks", "any_number", "leader_refuses" }) {
      var db = new CardDatabaseScript();
      void Add(string id, string name, CardType t, int cost) =>
        db.dict_Cards[id] = new ScriptableCardObject { cardDefinition = new CardDefinition { cardID = id, characterName = name, cardType = t, cardCost = cost } };
      Add("OP12-001", "Silvers Rayleigh", CardType.Leader, 0); Add("OP01-075", "Pacifista", CardType.Character, 4); Add("EB05-001", "Big", CardType.Character, 7);
      if (empty != "blocks") db.dict_Sets["OP01"] = new ScriptableCardSetObject { blockNumber = 1 };
      var g = new GameplayLogicScript { NoLimitNone = empty == "any_number", RefuseNone = empty == "leader_refuses" };
      if (empty == "formats") g.Formats.Clear();
      string said;
      try { OptcgBridge.RulesDumper.Build(g, db); said = "ok"; } catch (Exception e) { said = e.Message; }
      Console.WriteLine("build " + empty + ": " + said + " (style after: " + g.eMultiStyle + ")");
    }
    var dbs = new CardDatabaseScript();
    dbs.dict_Cards["OP12-001"] = new ScriptableCardObject { cardDefinition = new CardDefinition { cardID = "OP12-001", characterName = "L", cardType = CardType.Leader } };
    CardDatabaseScript.Instance = dbs;
    var logic = new GameplayLogicScript(); logic.Formats.Clear();
    UnityEngine.GameObject.Logic = logic;
    var dumper = new OptcgBridge.CardDumper { RulesPath = args[0] };
    typeof(OptcgBridge.CardDumper).GetMethod("Update", System.Reflection.BindingFlags.Instance | System.Reflection.BindingFlags.NonPublic).Invoke(dumper, null);
    Console.WriteLine("rules file written: " + System.IO.File.Exists(args[0]));
  }
}
"""
NEWTONSOFT = (Path(os.environ.get("OPTCG_ORIG_APP", Path.home() / "Downloads" / "1.45b_Mac" / "OPTCGSim.app"))
              / "Contents" / "Resources" / "Data" / "Managed" / "Newtonsoft.Json.dll")


@pytest.mark.skipif(not shutil.which("dotnet") or not NEWTONSOFT.exists(),
                    reason="needs dotnet and a sim download for Newtonsoft.Json.dll")
def test_the_rules_dump_stops_on_an_empty_part_and_says_which(tmp_path):
    """The bridge's own Loader.cs, built against a stand-in game, where one part of the rules at a time comes out empty."""
    proj = tmp_path / "stand-in"
    proj.mkdir()
    for name in ("Loader.cs", "BridgeArgs.cs"):
        shutil.copy(REPO / "bridge" / name, proj / name)
    (proj / "Game.cs").write_text(STAND_IN_GAME)
    (proj / "stand-in.csproj").write_text(
        '<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><OutputType>Exe</OutputType><TargetFramework>net10.0</TargetFramework>'
        "<Nullable>disable</Nullable><ImplicitUsings>disable</ImplicitUsings><LangVersion>latest</LangVersion>"
        "<UseAppHost>false</UseAppHost><NuGetAudit>false</NuGetAudit>"
        "<NoWarn>$(NoWarn);CS0649;CS0169;CS0414</NoWarn></PropertyGroup>"
        f'<ItemGroup><Reference Include="Newtonsoft.Json"><HintPath>{NEWTONSOFT}</HintPath></Reference></ItemGroup></Project>')
    env = {**os.environ, "DOTNET_NOLOGO": "1", "DOTNET_CLI_TELEMETRY_OPTOUT": "1", "DOTNET_ROOT": os.environ.get(
        "DOTNET_ROOT", "/opt/homebrew/opt/dotnet/libexec")}

    out = subprocess.run(["nice", "-n", "10", "dotnet", "run", "--project", str(proj), "--", str(tmp_path / "rules.json")],
                         env=env, capture_output=True, text=True, timeout=300)

    assert out.returncode == 0, out.stdout + out.stderr
    assert out.stdout.splitlines() == [
        "build none: ok (style after: Unlimited)",
        "build formats: [optcg] rules: formats is empty (style after: Unlimited)",
        "build blocks: [optcg] rules: blocks is empty (style after: Unlimited)",
        "build any_number: [optcg] rules: any_number is empty (style after: Unlimited)",
        "build leader_refuses: [optcg] rules: leader_refuses is empty (style after: Unlimited)",
        "[optcg] rules: formats is empty",
        "rules file written: False",
    ]
