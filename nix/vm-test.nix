# The NixOS module put through a Question Set in a VM.
#
# The round trip itself — a Set submitted, a Response posted back, the CLI
# printing it and exiting 0 — is already covered in-process by the crate tests.
# Doing it again here is only worth the VM for what wraps around it, which no
# in-process test can see: a unit that starts itself at boot, a Data Directory
# systemd creates and hands over, a database that outlives the process that made
# it, a server binary running from the store rather than a working tree, and the
# CLI on `PATH` with nothing set in the environment at all.
#
# Push delivery stays out of scope: it needs the browser vendors' push services,
# which a test VM has no route to. The server's own tests cover what gets sent.
{
  testers,
  git,
  # The flake's NixOS module, which closes over the flake's package — there is
  # no `pkgs.verkstead` for it to find by name.
  module,
  # What the VM runs: `verkstead-source`, deliberately, rather than the module's
  # own default. See where it is pinned below.
  package,
}:

let
  # Where the grilling half of this test works. Named once, up here, because the
  # probe, the machine's fixtures and the test script all say them — and a
  # sandbox built around a path one of them wrote down differently is one that
  # proves nothing.
  grillingRepo = "/srv/repos/grilling";
  account = "/srv/repos/account";

  # The service's home, which is the module's default. Nothing is read out of it
  # any more — the git identity and the gh login are settings files now — so what
  # it holds here is what has to stay outside a sandbox.
  home = "/var/lib/verkstead/home";

  # And the shared Rust build cache the module passes, which is what a session's
  # cargo and sccache write into. The module's own, said again here for the same
  # reason the home is: the probe looks for it by path.
  cacheDir = "/var/cache/verkstead";

  # Where the peer listener is put, which is not where it would go on its own.
  # The module's default is 8423, and a test that read the identity endpoint
  # there would answer the same whether the option reached the unit or the
  # binary's own default did — so it is moved, and what is looked for on the
  # command line, on the port and in the firewall's ruleset is this number.
  peerPort = 9423;

  # And the file the test attaches to the Conversation before its work starts,
  # which the probe then looks for inside. Named once for the probe's reason: the
  # test uploads it and the probe opens it, and two spellings would be a probe
  # reporting `absent` about a file that was really there.
  attached = "wireframe.png";

  # The ceiling the memory half of this test uses, and the cgroup a session is
  # the one thing the two halves of that subtest have to agree about: the probe
  # writes this figure and the test script reads it back off the kernel.
  #
  # 128 MB rather than the 8 GB a real session gets. What is being asked is
  # whether the kernel kills a cgroup that passes its ceiling and nothing
  # outside it, which is the same question at either figure — and a VM asked at
  # the real one would need nine gigabytes of a CI runner to answer it.
  ceiling = 128 * 1024 * 1024;

  # And what the runaway may take at the very most, which is what keeps a
  # ceiling that did not land a failed assertion rather than a dead VM: four
  # times the ceiling, and a quarter of the memory the machine below is given.
  runaway = 4 * ceiling;

  # And the swap the machine is given while that runs, which is what makes
  # `memory.swap.max` worth asserting rather than merely reading back. More than
  # the runaway wants past its ceiling — so a session that could reach swap
  # would push its pages out and *finish*, and the kill below is therefore the
  # kernel refusing it swap rather than the machine simply not having any.
  swap = runaway;

  # Where the service's own cgroup is, seen from outside the unit — which is
  # where the test script reads what the running server did with its delegated
  # subtree. Inside the unit it is `/sys/fs/cgroup` itself, that being what
  # `ProtectControlGroups = "private"` makes of it.
  unitCgroup = "/sys/fs/cgroup/system.slice/verkstead.service";

  # And that same figure as a sentence says it, which is what the server writes
  # into the Notice the human reads and into the note the carried session is
  # primed with. Written down rather than derived, because it is what the test
  # greps for at both ends: `ceiling::said` is where the rule lives, and this is
  # what it prints for the figure above — binary multiples under decimal names,
  # so 128 of 1024² reads `128 MB`.
  ceilingSaid = "128 MB";

  # Where the sessions of the memory subtest say what they were given, and stand
  # still until the test has looked at them.
  #
  # Under the shared build cache, which is the one directory a session may write
  # that this test can read from outside it: everything else a session has is
  # either its own Worktree, which the server is free to move, or inside a mount
  # namespace that goes with the session. The subtest makes it, and a session
  # that does not find it is one of the Conversation pressed earlier rather than
  # of this run — see `harness` below.
  channel = "${cacheDir}/memory";
in

testers.runNixOSTest {
  name = "verkstead-module";

  nodes.machine =
    {
      config,
      lib,
      pkgs,
      ...
    }:
    let
      # What a session's sandbox looks like from inside, reported one
      # `key=value` line at a time.
      #
      # The same shape as the sandbox tests in `crates/server/tests/suite/sandbox.rs`,
      # and for the same reason: a read-only bind and a directory nobody may
      # write look identical to `test -w`, so each path is attempted rather than
      # asked of its metadata.
      report = pkgs.writeShellScript "verkstead-sandbox-report" ''
        set -u

        say() { printf 'verkstead-probe %s=%s\n' "$1" "$2"; }

        dir() {
            if [ ! -d "$1" ]; then say "$2" absent; return; fi
            if (exec 3> "$1/.verkstead-probe") 2>/dev/null; then
                rm -f "$1/.verkstead-probe"
                say "$2" write
            elif ls "$1" >/dev/null 2>&1; then
                say "$2" read
            else
                say "$2" hidden
            fi
        }

        file() {
            if [ ! -f "$1" ]; then say "$2" absent; return; fi
            # Appending is the write, and it changes not a byte of what is
            # there. In a subshell, because a redirection that fails takes the
            # shell attempting it down with it.
            if (exec 3>> "$1") 2>/dev/null; then
                say "$2" write
            elif cat "$1" >/dev/null 2>&1; then
                say "$2" read
            else
                say "$2" hidden
            fi
        }

        worktree=$1

        dir "$worktree" worktree
        dir ${grillingRepo}/.git git-dir
        dir /srv/repos/inside sibling
        dir /nix nix

        # A bind's parents have to exist for it to land on, so the Repo is
        # inside as the scaffolding under its git directory — listed rather than
        # written to, because what is worth saying is what did *not* come in
        # with it.
        say repo-holds "$(ls -A ${grillingRepo} | sort | tr '\n' ' ')"

        dir "$HOME/.claude" claude-dir
        file "$HOME/.claude.json" claude-config
        file "$HOME/.gitconfig" gitconfig
        file "$HOME/.config/gh/hosts.yml" gh
        say home "$(ls -A "$HOME" | sort | tr '\n' ' ')"

        # The `gh` extension a stack is synced with, at the one path `gh` looks
        # for an extension in. Placed rather than told: `gh` has no variable
        # naming where one is, so the file on the machine's own `PATH` is bound
        # under the session's home — and what settles that `gh` really finds it
        # there is `gh` being asked, which no in-process test can do with a real
        # one. Everything else under the data directory stays writable.
        file "$HOME/.local/share/gh/extensions/gh-stack/gh-stack" gh-stack
        dir "$HOME/.local/share" data-directory
        if gh stack --help >/dev/null 2>&1; then
            say gh-finds-it ran
        else
            say gh-finds-it refused
        fi

        # The files the human attached to the Conversation, beside the skills in
        # the directory of Verkstead's own — read-only, because the copy is the
        # record. The listing is what says nothing else of the machine came in
        # under that name.
        dir /verkstead/attachments attachments
        file /verkstead/attachments/${attached} attached
        say verkstead-holds "$(ls -A /verkstead | sort | tr '\n' ' ')"

        # The shared Rust build cache, which on a module install is under
        # `/var/cache` rather than in the home above — so what a session's cargo
        # and sccache write goes somewhere the unit made and kept, and the
        # listing of HOME stays the two files it has always been.
        dir ${cacheDir} build-cache
        say cargo-home "''${CARGO_HOME-unset}"
        say wrapper "''${RUSTC_WRAPPER-unset}"
        say sccache-size "''${SCCACHE_CACHE_SIZE-unset}"
        # And the sccache the server resolved off this unit's own path, which is
        # the whole of what makes the compiling cached rather than only the
        # downloading.
        file "''${RUSTC_WRAPPER-/nowhere}" sccache

        # Out of the sandbox's own `/proc`, which is a fresh procfs in a pid
        # namespace of its own — so this says the mount happened as well as
        # saying what the hostname is.
        say hostname "$(cat /proc/sys/kernel/hostname)"
        say tmp-holds "$(ls -A /tmp | wc -l)"

        # The server the sandbox was started by, reached over the host's own
        # loopback. A network namespace of its own would find nothing there.
        if curl --silent --max-time 10 --output /dev/null \
            http://127.0.0.1:8422/api/v1/health; then
            say network reached
        else
            say network unreachable
        fi

        # What a session actually is. `claude` is node, and node is a JIT: it
        # aborts where it cannot make a page it wrote executable, which is a
        # hardening setting away either way.
        if node -e 'console.log("jit")' >/dev/null 2>&1; then
            say jit ran
        else
            say jit refused
        fi
      '';

      # And the sandbox itself, built around the Conversation the running
      # service made.
      #
      # The surface is `crates/server/src/sandbox.rs`'s to decide and its own
      # tests' to check. What no in-process test can ask is whether the packaged
      # unit permits one at all — the namespaces, the mounts, the `/proc` — so
      # that is what this runs under the service's hardening.
      probe = pkgs.writeShellScript "verkstead-sandbox-probe" ''
        set -eu

        # The worktree the running service made, found rather than named: which
        # directory it chose is the server's to decide, and a path written here
        # would be the test agreeing with itself about it.
        worktree=$(echo /var/lib/verkstead/worktrees/*)
        if [ ! -d "$worktree" ]; then
            echo "no worktree under the data directory" >&2
            exit 1
        fi

        # And the sccache a session compiles through, resolved off this unit's
        # own path rather than named by store path: that the module put one
        # within the service's reach is half of what the cache lines below ask,
        # and a path written here would be the test agreeing with itself again.
        if ! sccache=$(command -v sccache); then
            echo "no sccache on the unit's path" >&2
            exit 1
        fi

        # And the `gh` extension — resolved over the floor a session's `PATH` is
        # composed with rather than off this unit's own, because that is where
        # the server finds it. The extension is on the system profile and the
        # module's unit `path` does not name it: `/run/current-system/sw/bin`
        # leads `LINUX_PATH`, which `machine_path` composes under whatever the
        # server was started with, so `stack_extension` reaches a
        # system-profile program a unit file never mentioned. Both in
        # `crates/server/src/sandbox.rs`.
        if ! ghstack=$(PATH=/run/current-system/sw/bin:"$PATH" command -v gh-stack); then
            echo "no gh-stack on the floor a session's path is composed with" >&2
            exit 1
        fi

        # Followed to the file behind it, as the server does: what the profile
        # holds is a symbolic link into the store, and a read-only bind of a
        # link is a link inside pointing at a path nobody was granted.
        if ! ghstack=$(readlink -f "$ghstack"); then
            echo "the gh-stack on the profile leads nowhere" >&2
            exit 1
        fi

        # And the Conversation's attached files, found the way the worktree is:
        # the test put one there through the running service, so which directory
        # it landed in is the server's to decide.
        attachments=$(echo /var/lib/verkstead/attachments/*)
        if [ ! -d "$attachments" ]; then
            echo "no attachments directory under the data directory" >&2
            exit 1
        fi

        exec bwrap \
            --die-with-parent \
            --unshare-all --share-net --hostname verkstead \
            --ro-bind /nix /nix \
            --ro-bind /bin /bin \
            --ro-bind /etc /etc \
            --ro-bind /run/current-system /run/current-system \
            --proc /proc --dev /dev --tmpfs /tmp \
            --dir "$HOME" \
            --bind "$worktree" "$worktree" \
            --bind ${grillingRepo}/.git ${grillingRepo}/.git \
            --bind ${account}/.claude "$HOME/.claude" \
            --bind ${account}/.claude.json "$HOME/.claude.json" \
            --bind ${cacheDir} ${cacheDir} \
            --ro-bind "$sccache" /verkstead/bin/sccache \
            --ro-bind "$ghstack" \
                "$HOME/.local/share/gh/extensions/gh-stack/gh-stack" \
            --ro-bind "$attachments" /verkstead/attachments \
            --chdir "$worktree" \
            --setenv HOME "$HOME" \
            --setenv PATH /run/current-system/sw/bin:/nix/var/nix/profiles/default/bin:/usr/bin:/bin \
            --setenv CARGO_HOME ${cacheDir}/cargo \
            --setenv RUSTC_WRAPPER /verkstead/bin/sccache \
            --setenv SCCACHE_DIR ${cacheDir}/sccache \
            --setenv SCCACHE_CACHE_SIZE 30G \
            ${report} "$worktree"
      '';

      # A `claude` on the machine's own system profile, which is where a session
      # looks for its harness (ADR-0011) — and the whole of what makes the memory
      # subtest below a run of real *sessions* rather than a probe standing
      # beside one. What it is there to ask is what no probe can be: whether the
      # running server reads the kernel's account of the kill off the cgroup,
      # says so on the Timeline, carries the Conversation on by itself, and pulls
      # up at the third one in a row.
      #
      # It reads itself off the line `Agents::argv` composes for a Claude
      # session — `claude --model <model> <prompt> --session-id|--resume <id>
      # --dangerously-skip-permissions` — so the prompt is `$3`, which of the two
      # resumes this is, is `$4`, and the session's own name is `$5`. See
      # `crates/server/src/sessions.rs`.
      #
      # Its own tools are named by store path rather than looked for: a session's
      # `PATH` is composed over the system profile and holds plenty, but what
      # this runs has to be the same on a profile somebody has changed.
      harness = pkgs.writeShellScriptBin "claude" ''
        set -u

        PATH=${pkgs.coreutils}/bin:${pkgs.gnugrep}/bin:$PATH
        export PATH

        # The two questions that are not a session: the login a press asks about
        # before it starts anything, and the version the dependencies step
        # reads. Answered first, because neither of them carries a prompt — and
        # answered rather than refused, a Profile reading as signed out being a
        # press that never gets as far as a session.
        case "''${1-}" in
        auth)
            exit 0
            ;;
        --version)
            printf '1.0.0 (Claude Code)\n'
            exit 0
            ;;
        esac

        # Claude's own record of this conversation, which is what a carry-on
        # resumes: the server looks for it under the `projects/` entry named
        # after the Worktree, and a resume with nothing there is Verkstead's own
        # resume standing in for the harness's — which would be a carry-on
        # proving the wrong half. The entry is named the way
        # `sandbox::root::entry_named` names it, that being the rule claude
        # itself follows.
        entry=$(printf '%s' "$PWD" | tr -c 'a-zA-Z0-9' '-')
        mkdir -p "$HOME/.claude/projects/$entry"
        printf '%s\n' \
            '{"type":"assistant","message":{"content":[{"type":"text","text":"Working."}]}}' \
            >> "$HOME/.claude/projects/$entry/''${5-unnamed}.jsonl"

        # Every session of this test but the memory subtest's, which is the
        # grilling of the Conversation pressed further up: that press is made
        # long before there is a ceiling anything could be killed at, so a
        # session of it says a word and finishes. The directory is what the
        # subtest makes to say that it has begun.
        if [ ! -d ${channel} ]; then
            printf 'nothing to find out here\r\n'
            exit 0
        fi

        # And the session that has to still be there at the end, which is the
        # whole of what *alone* comes to: it stands still in a cgroup of its own
        # while another Conversation's sessions are killed three times over, and
        # is running still when they have been. The file is the test's word that
        # this is that session — placed before the press that starts it and taken
        # away once it is standing, so however many sessions follow, exactly one
        # has the role.
        if [ -f ${channel}/beside ]; then
            printf 'standing beside it\r\n'
            : > ${channel}/at-beside
            while [ ! -f ${channel}/go-beside ]; do sleep 0.05; done
            printf 'let go\r\n'
            exit 0
        fi

        # Which launch of the run this is, counted by the session rather than by
        # the test: the gate below has to be named before the session is there
        # to stand at it, and the only thing that knows a session has started is
        # the session.
        launch=$(cat ${channel}/launches 2>/dev/null || printf 0)
        launch=$((launch + 1))
        printf '%s' "$launch" > ${channel}/launches

        say() {
            printf 'verkstead-session %s.%s=%s\n' "$launch" "$1" "$2" \
                >> ${channel}/report
        }

        # Which of the two resumes this launch is, and whether it was told what
        # stopped the session before it. The prompt is grepped rather than kept:
        # a whole prime is some thousands of words of skill, and what the
        # assertion is about is one sentence of it.
        case "''${4-}" in
        --resume) say resumed yes ;;
        *) say resumed no ;;
        esac

        if printf '%s' "''${3-}" | grep -q 'memory ceiling of ${ceilingSaid}'; then
            say primed yes
        else
            say primed no
        fi

        printf 'session %s\r\n' "$launch"

        # Standing still until the test has read the cgroup the server made for
        # this session off the kernel, which is the one assertion that has to be
        # made while the session is still alive to be in one.
        : > ${channel}/at-"$launch"
        while [ ! -f ${channel}/go-"$launch" ]; do sleep 0.05; done

        # And the runaway, which says nothing about itself: what it is is its
        # ending, and a word in this source would be a word in the Capture
        # whichever way it went. Bounded at four times the ceiling, so a ceiling
        # that did not land is a failed assertion rather than a dead VM — a
        # session that comes back from this says so, and nothing else does.
        ${pkgs.python3}/bin/python3 -c 'held = [bytearray(8 * 1024 * 1024) for _ in range(${
          toString (runaway / (8 * 1024 * 1024))
        })]'
        say survived "$?"
      '';

      # One process put inside a cgroup and then replaced by what it was asked
      # to run, which is the shape of a session's own placing: a process joins
      # its cgroup *before* it execs, so that everything it goes on to start is
      # in there with it — see `crates/server/src/sandbox/ceiling.rs`, where the
      # server does the same between its fork and its exec.
      placed = pkgs.writeShellScript "verkstead-placed" ''
        set -eu
        cgroup=$1
        shift
        echo $$ > "$cgroup/cgroup.procs"
        exec "$@"
      '';

      # And the memory half of the probe: a session's cgroup made the way the
      # server makes one, a runaway inside it, and a second session beside it
      # that has to still be running afterwards.
      #
      # The subtree is found exactly as the server finds it — the cgroup2 mount
      # point composed with what `/proc/self/cgroup` says — so that a hardening
      # setting which takes the delegation away fails here rather than in a
      # session on the Annex.
      ceilingProbe = pkgs.writeShellScript "verkstead-ceiling-probe" ''
                set -u

                # The tools this reads with, put on the path rather than left to
                # be found: what the unit's own `path` holds is what the *server*
                # needs — bwrap, gh, sccache — and this probe runs under the unit
                # rather than inside a sandbox, so it has no system profile to
                # reach for. Unlike the sandbox probe above, whose `PATH` is the
                # one a session is given.
                PATH=${pkgs.coreutils}/bin:${pkgs.gnused}/bin:${pkgs.gawk}/bin:$PATH
                export PATH

                say() { printf 'verkstead-ceiling %s=%s\n' "$1" "$2"; }

                mount=$(awk '$0 ~ / - cgroup2 / { print $5; exit }' /proc/self/mountinfo)
                if [ -z "$mount" ]; then say mount none; exit 1; fi
                own=$(sed -n 's/^0:://p' /proc/self/cgroup)
                dir="$mount$own"
                dir=''${dir%/}
                [ -d "$dir" ] || dir=$mount
                say mount "$mount"
                say own "$own"

                # Arranged the way the server arranges its own: this process out of the
                # root, so that the root holds no process, and then `memory` offered to
                # the root's children. A cgroup may hold processes or offer a controller
                # to its children and never both.
                if mkdir -p "$dir/server" \
                    && echo $$ > "$dir/server/cgroup.procs" \
                    && echo +memory > "$dir/cgroup.subtree_control"; then
                    say arranged yes
                else
                    say arranged no
                    exit 1
                fi

                open() {
                    mkdir -p "$dir/$1" \
                        && echo 0 > "$dir/$1/memory.swap.max" \
                        && echo ${toString ceiling} > "$dir/$1/memory.max" \
                        && echo 1 > "$dir/$1/memory.oom.group"
                }

                open session-0 && say opened yes || say opened no
                open session-1 && say beside yes || say beside no

                # Read back rather than echoed: an unaccepted write is an error, so what
                # is in these files is the kernel's own word for what this cgroup may do.
                say swap "$(cat "$dir/session-0/memory.swap.max")"
                say max "$(cat "$dir/session-0/memory.max")"
                say group "$(cat "$dir/session-0/memory.oom.group")"

                # The second session, started first so that it is running while the
                # first one dies.
                ${placed} "$dir/session-1" ${pkgs.coreutils}/bin/sleep 300 &
                beside=$!

                # The runaway, which says nothing at all: what it is is its exit
                # status, and the shell prints the whole command line of a child
                # the kernel killed — so a word in this source would be a word
                # in the journal whichever way it went.
                ${placed} "$dir/session-0" ${pkgs.python3}/bin/python3 -c '
        held = []
        while sum(len(block) for block in held) < ${toString runaway}:
            held.append(bytearray(8 * 1024 * 1024))
        '
                say runaway "$?"
                say events "$(tr '\n' ' ' < "$dir/session-0/memory.events")"

                # What *alone* comes to: the session beside it, and this process — which
                # is standing in for the server — both still running.
                kill -0 "$beside" 2>/dev/null && say beside-alive yes || say beside-alive no
                say server-alive yes

                # And the teardown, which is a `rmdir` of a cgroup with nothing in it.
                echo 1 > "$dir/session-0/cgroup.kill" 2>/dev/null
                rmdir "$dir/session-0" && say torndown yes || say torndown no
                [ -d "$dir/session-1" ] && say beside-kept yes || say beside-kept no

                kill "$beside" 2>/dev/null
                echo 1 > "$dir/session-1/cgroup.kill" 2>/dev/null
                rmdir "$dir/session-1" 2>/dev/null
      '';
    in
    {
      imports = [ module ];

      services.verkstead.enable = true;

      # Not an oversight, and not to be helpfully removed: the module defaults to
      # the released binary, and a test fed that would be exercising whatever the
      # last release contains rather than the tree it is run against — which makes
      # it worthless as a check on a branch. The pin is about *what* is tested,
      # not about network access: a `fetchurl` is a fixed-output derivation and
      # the binary would download here perfectly well.
      services.verkstead.package = package;

      # The peer listener, moved off the module's own default so that reading it
      # proves the option carried rather than the binary's default — see
      # `peerPort` above. Every interface all the same, which is what the option
      # is for: what a device dials this machine on is a LAN or a tailnet
      # address, and the firewall rule the module opens is what lets one arrive.
      services.verkstead.peerListen = "0.0.0.0:${toString peerPort}";

      # The directories the unit is told to bind, and so the whole of what the
      # service can see of this machine. The service refuses to start on one that
      # is not there. Two of them, so that the namespace is exercised where it
      # has real work to do: one under `/home`, which the hardening replaces with
      # an empty tmpfs and the module then binds back through, and one outside
      # it. The unit coming up at all is what says both arrived.
      #
      # `/home/unbound` below is deliberately not among them: it is what the
      # other half of this proves, a repository the unit was never told about.
      services.verkstead.paths = [
        "/srv/repos"
        "/home/bound"
      ];

      systemd.tmpfiles.rules = [
        "d /srv/repos 0755 root root -"
        "d /home/bound 0755 root root -"
        "d /home/unbound 0755 root root -"
        # The Agent Profile's pair, owned by the service because a session
        # writes its own session logs and settings into it. The repository a
        # Conversation is grilled about is deliberately not here: `committed`
        # makes that one as root and hands it over afterwards, since git refuses
        # to work in a repository belonging to somebody else whichever way round
        # the two are.
        "d ${account} 0755 verkstead verkstead -"
        "d ${account}/.claude 0755 verkstead verkstead -"
        "f ${account}/.claude.json 0644 verkstead verkstead - {}"
      ];

      # Tailscale, because the Remote access section is the one part of the
      # workbench whose whole subject is another daemon on the same machine —
      # and reaching it means reaching a unix socket under `/run` from inside
      # the unit's own hardening, which nothing in-process can show. The crate
      # tests put a shell script where `tailscale` goes precisely so they need
      # no daemon; this is the other half, and the only place a relaxation the
      # unit turns out to need would be caught.
      #
      # Userspace networking so that nothing here wants a TUN device: what is
      # being asked is whether the service can talk to `tailscaled`, and a
      # tailnet this VM has no route to join would be asking something else.
      # Unauthenticated, therefore — the daemon comes up, answers, and reports a
      # machine that is not logged in, which is a state the pane already draws.
      services.tailscale.enable = true;
      services.tailscale.interfaceName = "userspace-networking";

      # The CLI finds its own git through the package's wrapper; this one is here
      # so the test can build the repository the CLI then reads.
      #
      # curl and node are the two tools the sandbox probe runs *inside* a sandbox,
      # and they are on the system profile rather than named by store path because
      # that profile is what a session's `PATH` points at — so finding them there
      # is part of what is being asked.
      #
      # `gh` and `gh-stack` are there for the same reason and for one more: the
      # extension is the one program a session is given somewhere other than
      # where the machine keeps it, and the only thing that settles whether `gh`
      # really finds it there is a real `gh` being asked inside a real sandbox.
      # The box's own configuration carries the pair too — see
      # `crates/server/src/annex/box/configuration.nix.in`.
      environment.systemPackages = [
        git
        pkgs.curl
        pkgs.gh
        pkgs.gh-stack
        pkgs.nodejs

        # And a `claude` where a session looks for one, which is what lets the
        # memory subtest be a run of real sessions under the real server — see
        # `harness` above for what it does, and why it is on this profile rather
        # than inside a sandbox the test builds.
        harness
      ];

      # A sandbox under the packaged unit, run on demand rather than at boot.
      #
      # The hardening is not copied — it *is* `verkstead.service`'s, read straight
      # off the module's own output, so a setting that drifts here cannot drift
      # away from what the service runs under. Only what makes it a probe rather
      # than a server is replaced: what it runs, and that it runs once.
      systemd.services.verkstead-sandbox-probe = {
        description = "A sandbox started under Verkstead's own unit";

        # Including the service's `PATH`, so the bwrap the probe calls is the one
        # the module put within the server's reach and not one this test found.
        path = config.systemd.services.verkstead.path;

        serviceConfig = config.systemd.services.verkstead.serviceConfig // {
          ExecStart = "${probe}";
          Type = "oneshot";
          Restart = "no";
        };
      };

      # And a session's Memory Ceiling under the same unit, the same way
      # (ADR-0032). What no in-process test can ask is whether the packaged unit
      # really hands the server a cgroup subtree it can write — `Delegate` says
      # one thing and the hardening's `ProtectControlGroups` can take it
      # straight back — and whether a cgroup that passes its ceiling is killed
      # without the unit going with it.
      #
      # The hardening is not copied here either: it is `verkstead.service`'s,
      # read off the module's own output, so a setting that took the delegation
      # away would fail this.
      systemd.services.verkstead-ceiling-probe = {
        description = "A session's memory ceiling under Verkstead's own unit";

        path = config.systemd.services.verkstead.path;

        serviceConfig = config.systemd.services.verkstead.serviceConfig // {
          ExecStart = "${ceilingProbe}";
          Type = "oneshot";
          Restart = "no";
        };
      };

      # Room for the runaway above and the server beside it. The default a test
      # VM gets is a gigabyte, which a ceiling that failed to land would fill.
      virtualisation.memorySize = 2048;

      # And room on the disk for the swap the memory subtest turns on, which the
      # default — a root image sized to the closure — has not got.
      virtualisation.diskSize = 3072;

      # And the one thing the test harness does that this subtest cannot live
      # with: NixOS's test instrumentation sets `vm.panic_on_oom = 2`, so that a
      # VM which runs out of memory stops with a kernel panic rather than
      # limping. At `2` that covers a *cgroup's* own out-of-memory as well as the
      # machine's — so the kill this subtest is about would take the VM down,
      # and a test for a session dying alone would be a test that killed
      # everything. Off here, where an out-of-memory is the subject rather than
      # a symptom of something gone wrong.
      boot.kernel.sysctl."vm.panic_on_oom" = lib.mkForce 0;

      # The fixtures, in the system closure rather than written from the test
      # script, so the YAML stays YAML and is not two layers of escaping deep.
      environment.etc = {
        "verkstead-vm-test/set.yaml".text = ''
          # A Question Set as an agent sends it. `project`, `branch` and `diff`
          # are absent on purpose: the CLI derives the first two from the
          # working directory, the server composes the third off the Worktree
          # the Set was asked from, and whatever a Set claims of any of them is
          # overwritten.

          title: Does the module hold up in a VM?

          preface: |
            Asked from inside the test VM, so that something has to travel the
            whole way: agent to server to human's device and back again.

          questions:
            - label: Q1
              text: Did the service come up on its own?
              options:
                - n: 1
                  text: It did, and its database is in the data directory.
                  recommended: true
                - n: 2
                  text: It did not.

            - label: Q2
              text: Anything else worth recording?
        '';

        # Two Responses of the same shape, distinguishable in the CLI's output, so
        # a test that answers two Sets can tell which answer reached which agent.
        #
        # JSON rather than YAML, because they go in the way the browser sends
        # one: the human answers in the viewer, and the viewer's own namespace
        # is what it posts to. The agents' half of the wire speaks YAML and is
        # exercised on the way *out* — the CLI submits its Set that way, and
        # reads its Response back that way.
        "verkstead-vm-test/first-response.json".text = builtins.toJSON {
          answers = [
            {
              label = "Q1";
              selected = 1;
            }
            {
              label = "Q2";
              free_text = "The first Set came back to the agent that asked it.";
            }
          ];
          comment = "Posted through the same API the web UI posts through.\n";
        };

        # A gitconfig and a gh login of the machine's own, neither of which a
        # session has any business seeing: who a commit is by and what `gh` is
        # logged in as are settings files in the Data Directory now, and reach a
        # session in its environment. Both are here so that "no credentials of
        # the host's inside" is a claim about files that exist rather than about
        # ones nobody made.
        "verkstead-vm-test/gitconfig".text = ''
          [user]
          	name = Whoever The Host Is
          	email = host@verkstead.invalid
        '';

        "verkstead-vm-test/gh-hosts.yml".text = ''
          github.com:
              user: nobody
        '';

        "verkstead-vm-test/second-response.json".text = builtins.toJSON {
          answers = [
            {
              label = "Q1";
              selected = 1;
            }
            {
              label = "Q2";
              free_text = "The second agent recovered its wait across the restart.";
            }
          ];
          comment = "Answered after the service had been stopped and started under it.\n";
        };
      };
    };

  testScript = ''
    import json
    import re
    import shlex

    # Where the agents' Sets are asked from. The name is distinctive so that
    # finding it in the human's page proves the CLI derived it from *this*
    # directory.
    REPO = "/root/vm-project"

    # Likewise distinctive, and for the same reason: "main" would match the
    # page's own `<main>` and prove nothing.
    BRANCH = "vm-branch"


    # The Conversation the agents here ask from, filled in once there is a Repo
    # to hang one off. Every Set is asked from one, and what says which is the
    # base URL a session is given — see `asking_from` below.
    ASKING_FROM = None


    def asking_from():
        """The base URL a session on the Conversation above is given, which is
        what the sandbox sets `VERKSTEAD_SERVER` to."""
        assert ASKING_FROM is not None, "no Conversation to ask from yet"
        return f"http://127.0.0.1:8422/conversations/{ASKING_FROM}"


    def ask(name):
        """Start `verkstead ask` the way an agent does — in the background, so the
        wait outlives the caller — and leave its stdout, stderr and exit status
        in a directory of its own.

        `VERKSTEAD_SERVER` is what a session's sandbox is given: the server,
        scoped to the Conversation it is asking from. Nothing else in the
        environment is set, and nothing about the Set says which Conversation it
        belongs to — the URL is the whole of the attribution.

        Every descriptor of the backgrounded subshell is redirected, the two the
        agent's own output goes to and the rest besides: anything it inherited
        would hold the test driver's pipe open, and the driver waits for that
        pipe to close before it moves on.
        """
        machine.succeed(f"mkdir -p /root/{name}")
        machine.succeed(
            f"( cd {REPO} && VERKSTEAD_SERVER={asking_from()}"
            " verkstead ask /etc/verkstead-vm-test/set.yaml"
            f" > /root/{name}/response.yaml 2> /root/{name}/log;"
            f" echo $? > /root/{name}/status )"
            " < /dev/null > /dev/null 2>&1 &"
        )


    def timeline():
        """The Conversation the agents here ask from, as the workbench reads it —
        which is where a Set arrives now that there is no list of them."""
        return json.loads(
            machine.succeed(
                "curl -sf"
                f" http://127.0.0.1:8422/api/ui/conversations/{ASKING_FROM}"
            )
        )["timeline"]


    def sets_on_timeline():
        """Every Question Set on that Timeline, oldest first."""
        return [
            event["QuestionSet"] for event in timeline() if "QuestionSet" in event
        ]


    def waiting(name):
        """The id of the Set the agent in `name` submitted, once the server has
        taken it.

        Asked of the server rather than of the agent: a wait that goes to plan
        is silent, so the CLI says nothing between submitting a Set and printing
        the Response. The Timeline of the Conversation it was asked from is
        where an arrival shows, and a Set that is neither answered nor locked
        reads there as `Waiting` — so with one agent asking at a time, the Set
        waiting there is that agent's.
        """
        machine.wait_until_succeeds(
            "curl -sf"
            f" http://127.0.0.1:8422/api/ui/conversations/{ASKING_FROM}"
            " | grep -q Waiting"
        )
        asked = sets_on_timeline()
        still_waiting = [
            found for found in asked if "Waiting" in found["standing"]
        ]
        assert len(still_waiting) == 1, (
            f"expected the one Set {name} asked to be waiting, got:\n{asked}"
        )

        # The agent has to still be there to be answered: a CLI that submitted
        # and then died would leave the Set waiting just the same.
        assert not machine.succeed(
            f"test -e /root/{name}/status && cat /root/{name}/status || true"
        ).strip(), f"{name} exited before its Set was answered"

        return still_waiting[0]["set_id"]


    def answer(set_id, fixture):
        """Answer a Set the way the human does: the viewer's own namespace, in
        JSON, which is the one route a browser posts a Response through from the
        workbench and from a phone alike.

        Not scoped to a Conversation, unlike everything the agents' half does: a
        Set is answered by whoever has its id, and which Conversation it belongs
        to is the server's to know. The outcome comes back in the body rather
        than as a status — every one of them is something the viewer has to say
        in words — so `curl -sf` proves nothing on its own and the answer is
        read.
        """
        outcome = machine.succeed(
            "curl -sf -X POST -H 'Content-Type: application/json'"
            f" --data-binary @/etc/verkstead-vm-test/{fixture}"
            f" http://127.0.0.1:8422/api/ui/sets/{set_id}/response"
        ).strip()
        assert outcome == '"Accepted"', f"the Response was answered {outcome}"


    def collect(name):
        """Wait for the agent in `name` to finish, insist it exited 0, and take
        what it printed."""
        machine.wait_until_succeeds(f"test -s /root/{name}/status")
        status = machine.succeed(f"cat /root/{name}/status").strip()
        if status != "0":
            log = machine.succeed(f"cat /root/{name}/log")
            raise AssertionError(f"the CLI exited {status}:\n{log}")
        return machine.succeed(f"cat /root/{name}/response.yaml")


    def status_code(url):
        return machine.succeed(
            f"curl -s -o /dev/null -w '%{{http_code}}' '{url}'"
        ).strip()


    start_all()

    with subtest("the service starts itself at boot"):
        # Nothing above this line started it. It is `wantedBy` multi-user.target,
        # so by the time the target is reached it is either running or the
        # module is wrong.
        machine.wait_for_unit("multi-user.target")
        machine.succeed("systemctl is-active --quiet verkstead.service")
        machine.wait_for_open_port(8422)
        machine.succeed("curl -sf http://127.0.0.1:8422/api/v1/health")

    with subtest("the peer listener answers the identity on the port the option named"):
        # A second listener of its own, on a port the module named rather than
        # one the binary defaulted to, presenting a certificate this machine
        # made for itself at its first start — and saying what it is to a caller
        # that has shown nothing at all.
        #
        # This sits before the subtest below that goes looking for the Workbench
        # Key, and that is the whole point of where it is: nothing here is
        # logged in to anything, and the identity endpoint is the one route on
        # this listener nobody has to be anybody to read. A linking that needed
        # a secret before it could start would be a linking nobody could ever
        # start.
        #
        # What the unit is passing is readable in the unit, which is what
        # passing flags rather than setting the environment is for: a human
        # wondering where the peer listener went reads `systemctl cat`.
        unit = machine.succeed("systemctl cat verkstead.service")
        assert "--peer-listen 0.0.0.0:${toString peerPort}" in unit, (
            f"the option did not reach the command line:\n{unit}"
        )

        machine.wait_for_open_port(${toString peerPort})

        # `--insecure` because the certificate is self-signed and made out to
        # the device id rather than to an address: what proves the far end in a
        # cluster is the fingerprint compared afterwards, and there is no
        # authority anywhere in one for curl to check a chain against. That
        # comparison is the next assertion but one.
        identity = json.loads(
            machine.succeed(
                "curl -sf --insecure"
                " https://127.0.0.1:${toString peerPort}/api/peer/v1/identity"
            )
        )

        # The id, which is what a record and a URL name this device by: sixteen
        # random bytes as hex, invented at the first start this VM ever had.
        assert re.fullmatch(r"[0-9a-f]{32}", identity["device"]), (
            f"the identity names no device: {identity}"
        )

        # And the fingerprint of the certificate the handshake just carried.
        # Both are checked against the startup line rather than only against
        # their own shape: a device that answered with an id and a certificate
        # other than the ones it came up on would answer this exactly as well.
        printed = machine.succeed("journalctl -u verkstead.service --no-pager -o cat")
        assert identity["device"] in printed, (
            f"the id answered is not the one the startup line printed:\n{printed}"
        )
        assert identity["fingerprint"] in printed, (
            f"nor is the fingerprint, which is what a human compares two "
            f"machines by:\n{printed}"
        )

        # Then the three read off the machine rather than kept anywhere. The
        # name is the hostname — nothing is configured and nothing is typed —
        # and the OS is the platform's own word, which is the plain one here: a
        # *Linux (WSL)* is read off a kernel release no VM has.
        hostname = machine.succeed("hostname").strip()
        assert identity["name"] == hostname, (
            f"the device is shown as {identity['name']!r} on a machine called "
            f"{hostname!r}"
        )
        assert identity["os"] == "Linux", f"this VM reads as {identity['os']!r}"

        # And every address a peer could dial it on, which on this machine is
        # what its own interfaces carry: the tailnet half is empty, the daemon
        # next door having joined none. The loopback is not among them and is
        # not meant to be — a peer handed one would reach itself.
        interfaces = machine.succeed(
            "ip -o -4 addr show scope global | awk '{print $4}' | cut -d/ -f1"
        ).split()
        assert interfaces, "this VM has no address of its own to advertise"
        for address in interfaces:
            assert address in identity["addresses"], (
                f"{address} is on this machine and not in {identity['addresses']}"
            )
        assert "127.0.0.1" not in identity["addresses"], (
            f"the loopback is nowhere a peer can dial: {identity['addresses']}"
        )

    with subtest("the module opens the peer port on the host's firewall"):
        # A NixOS host firewalls by default, so a peer listener bound to every
        # interface behind a shut port is a feature that silently does not work:
        # the device dialling in times out, and nothing on either machine says
        # why. `openFirewall` is on for that reason, and this is the ruleset it
        # produced rather than the option that was set.
        #
        # The port is the one `peerListen` named above, which is what says the
        # rule follows the listener rather than standing on 8423 whatever the
        # option says. What a host that turned the option *off* is left with is
        # nix/module-peer.nix's — one machine boots with its firewall one way.
        rules = machine.succeed("nixos-firewall-tool show")
        assert "dpt:${toString peerPort}" in rules, (
            f"the peer port is shut on a host that opened it:\n{rules}"
        )

        # And the workbench's own port is not opened, which is the other half of
        # what the option says: what reaches that one from another device is
        # `tailscale serve` on the tailnet rather than anything arriving here.
        assert "dpt:8422" not in rules, (
            f"the workbench port is open to this machine's network:\n{rules}"
        )

    with subtest("the workbench is behind the key, and the startup line hands it over"):
        # Everything of the human's is gated — the viewer's own namespace and the
        # pages it is served from alike — because a session's network is this
        # machine's own and nothing about the socket tells a browser apart from
        # an agent (ADR-0015). What the gate is made of is the crate tests'
        # subject; what needs a VM is that a packaged install comes up behind it
        # with nobody having configured anything, and that there is a way in
        # without a secret being handed over out of band.
        #
        # The health endpoint above is deliberately not one of them: it is open,
        # and it is what said the service was up before anybody had a key.
        assert status_code("http://127.0.0.1:8422/") == "401"
        assert status_code("http://127.0.0.1:8422/api/ui/repos") == "401"

        # And the way in is the line the daemon printed as it came up. A machine
        # started from a unit file has no tray to press **Open** in, so the
        # journal is where the login link is — the address with the key on it,
        # which is the whole of what lets a device in.
        printed = machine.succeed("journalctl -u verkstead.service --no-pager -o cat")
        found = re.search(r"\?key=([A-Za-z0-9_-]+)", printed)
        assert found, f"the startup line carries no login link:\n{printed}"

        # Kept where every `curl` below picks it up, which is what makes the rest
        # of this file the browser that followed that link rather than a stranger
        # on the loopback. A `.curlrc` is where a curl keeps a cookie, and the
        # test driver's own shell exports `HOME=/root`.
        cookie = f'cookie = "workbench_key={found.group(1)}"\n'
        machine.succeed(f"printf %s {shlex.quote(cookie)} > /root/.curlrc")

        # Which is the whole of being logged in: the same two requests, from the
        # same machine, now answered.
        assert status_code("http://127.0.0.1:8422/") == "200"
        assert status_code("http://127.0.0.1:8422/api/ui/repos") == "200"

    with subtest("the database is in the data directory, owned by the service"):
        # The server opens the database before it binds, so the open port above
        # already says the file exists; what is asserted here is where it is and
        # whose it is.
        owner = machine.succeed("stat -c %U:%G /var/lib/verkstead/verkstead.db").strip()
        assert owner == "verkstead:verkstead", f"the database is owned by {owner}"

        directory = machine.succeed("stat -c %U:%G:%a /var/lib/verkstead").strip()
        assert directory == "verkstead:verkstead:750", f"the data directory is {directory}"

    with subtest("the server run from the store serves the viewer built into it"):
        # The viewer is inside the binary rather than beside it, so there is
        # nothing to point the server at and nothing that can be missing from the
        # package — but a build that embedded an empty directory would still start,
        # answer the API, and hand the phone a blank page. This is what catches
        # that, and nothing in-process can: the tests there stand up a fixture site
        # of their own precisely so they need no `pnpm build`.
        document = machine.succeed("curl -sf http://127.0.0.1:8422/")
        assert '<div id="app">' in document, f"no viewer at the root:\n{document}"

        # And the bundles it names are there under the names it names them by,
        # which is the half a document alone does not prove.
        bundles = re.findall(r'(?:href|src)="(/assets/[^"]+)"', document)
        assert bundles, f"the document names no bundle:\n{document}"
        for bundle in bundles:
            machine.succeed(f"curl -sf -o /dev/null http://127.0.0.1:8422{bundle}")

    with subtest("the update check is on by default, and a GitHub out of reach costs nothing"):
        # What the unit is running is readable in the unit, which is the point of
        # passing flags rather than setting the environment: with `updateCheck`
        # left alone, the opt-out is not among them.
        unit = machine.succeed("systemctl cat verkstead.service")
        assert "--no-update-check" not in unit, f"the check is off by default:\n{unit}"

        # And there is no route out of this VM, so the poll behind that check is
        # failing — which is the whole of what a failed poll is meant to cost.
        # The viewer is still answered, saying there is nothing to update to, and
        # the service is still up. The verdicts themselves are the server's own
        # tests' subject; what needs a VM is that a service reaching for GitHub
        # from inside this sandbox does not fall over.
        notice = machine.succeed("curl -sf http://127.0.0.1:8422/api/ui/update").strip()
        assert notice == '"Current"', f"the Update Notice said {notice}"
        machine.succeed("systemctl is-active --quiet verkstead.service")

    def committed(path, branch=BRANCH, owner="verkstead:verkstead"):
        """A git repository at `path`, with one commit on `branch`, belonging to
        whoever will be working in it.

        The owner is not decoration. The service reads these repositories and
        writes them — `git worktree add` writes the repository's git directory,
        not just a checkout — and git refuses to read one it finds under another
        user at all, before Verkstead gets a say. So a Repo the service is given
        is one it has to own, and a fixture left as root's would be testing an
        arrangement nothing can work in.
        """
        machine.succeed(f"git -c init.defaultBranch={branch} init -q {path}")
        machine.succeed(f"echo committed > {path}/tracked.txt")
        machine.succeed(f"git -C {path} add -A")
        machine.succeed(
            f"git -C {path} -c user.name=Verkstead -c user.email=vm@verkstead.invalid"
            " -c commit.gpgsign=false commit -q -m init"
        )
        machine.succeed(f"chown -R {owner} {path}")


    def register(path):
        """Ask the server to take on the repository at `path`, and hand back the
        outcome it named."""
        return machine.succeed(
            "curl -sf -X POST -H 'Content-Type: application/json'"
            f" -d '{{\"path\":\"{path}\"}}'"
            " http://127.0.0.1:8422/api/ui/repos"
        ).strip()


    def named(answer):
        """The outcome an answer names, whichever of the two shapes it came in.

        An outcome that carries something is an object under its own name — a
        registration hands back the Repo it made — and one that carries nothing
        is the name by itself. What every assertion here is about is which of
        them was said, so the name is what this reads out."""
        said = json.loads(answer)

        return said if isinstance(said, str) else next(iter(said))


    def post(path, body):
        """POST a JSON body to the viewer's own namespace, and hand back what
        came back — which is what the workbench would have received."""
        return machine.succeed(
            "curl -sf -X POST -H 'Content-Type: application/json'"
            f" -d {shlex.quote(json.dumps(body))}"
            f" http://127.0.0.1:8422{path}"
        ).strip()


    def opened(conversation):
        """One Conversation as the workbench reads it: the Timeline, where every
        Notice Verkstead wrote about it is, and the badge that says what it is
        waiting on."""
        return json.loads(
            machine.succeed(
                "curl -sf"
                f" http://127.0.0.1:8422/api/ui/conversations/{conversation}"
            )
        )


    def notices(conversation):
        """Every Notice on that Timeline, oldest first — which is where a run
        nobody was watching says what it decided."""
        return [
            event["Notice"]
            for event in opened(conversation)["timeline"]
            if "Notice" in event
        ]


    def settings():
        """`config.yaml` as the settings page reads it."""
        return json.loads(
            machine.succeed("curl -sf http://127.0.0.1:8422/api/ui/settings")
        )


    def settings_saved(**changed):
        """Save the whole of `config.yaml` back the way the settings page saves
        it — `POST /api/ui/settings` — with `changed` laid over what it reads
        first.

        Read and then saved, because one request is the whole file: a section
        left out of a save is a section emptied, so every part of it the caller
        is not changing goes back exactly as it was read a moment before. A
        value nobody typed goes back empty rather than as the default it is
        being shown as, and the installation's own binds are filtered out, being
        the unit's word rather than anything this file holds. The languages are
        not in it at all: a language's switch and size are its Language plugin's,
        saved on the Plugins page, so this save leaves the build cache's size the
        default the sandbox probe reads further down. The Author goes back as
        read too: a `null` uuid, on a machine with no Author yet, is the save
        that makes the first.

        **The settings that hold for the whole cluster are the exception**
        (ADR-0033): how a conflict is resolved, whether Done shares the record
        to the pull request, the comments a review never addresses, what becomes
        of an archived Conversation and whether a roadmap's stages run side by
        side are each a **Replicated record** rather than a key of this file,
        and they reach this endpoint as an *action* — so every one of them is
        sent as `Keep` here, beside the Instructions text and the declared MCP
        servers that already were. A read and a save are two moments, and a
        value read here and handed straight back could land on top of a newer
        one written on another device.
        """
        stood = settings()

        sending = {
            "git_author": stood["git_author"],
            # A token is a Forge's now, so what says *touch none of them* is
            # naming none rather than a word standing in for the one there was.
            "tokens": [],
            # And what becomes of an archived Conversation, left where it is:
            # both steps are one record for the whole cluster, and this helper
            # has nothing to say about them.
            "cleanup": "Keep",
            "at_once": {
                **{
                    which: str(stood["at_once"][which])
                    if stood["at_once"][f"{which}_configured"]
                    else ""
                    for which in ("roadmap_stages", "conversations")
                },
                # The tick those two numbers stand under, left where it is: the
                # numbers are this machine's and go back as they were read, the
                # tick is the cluster's and is the Scheduling pane's alone to
                # send.
                "stages_side_by_side": "Keep",
            },
            # And the two the Git pane speaks for, left where they are for the
            # reason above.
            "conflict_resolution": "Keep",
            "share_on_done": "Keep",
            "sandbox_binds": [
                f"{entry['repo']}={entry['path']}" if entry["repo"] else entry["path"]
                for entry in stood["paths"]["binds"]
                if entry["source"] == "Settings"
            ],
            # And the memory ceiling as the page would send it: what somebody
            # wrote, and the empty string for the device's own default being
            # shown — which is what leaves this machine at the 8 GB the unit
            # passes until the memory subtest writes a figure of its own. `null`
            # on a platform that bounds what a session reaches and not what it
            # takes, where the page draws no field at all.
            "session_memory_ceiling": (
                stood["memory_ceiling"]["size"]
                if stood["memory_ceiling"] and stood["memory_ceiling"]["size_configured"]
                else ""
            ),
            "ignored_comments": "Keep",
            "mcp_servers": "Keep",
            "instructions": "Keep",
        }
        sending.update(changed)

        return json.loads(post("/api/ui/settings", sending))


    def save_author(name, email):
        """Write the git author down the way the settings page writes it, and
        the way the wizard's git step writes it on a machine nobody has set up
        yet.

        Its own read of the page before the save's, for the uuid and the display
        name: those two go back as they came, and a save that invented either
        would be writing a second Author rather than filling this one in.
        """
        stood = settings()

        saved = settings_saved(
            git_author={
                "id": stood["git_author"]["id"],
                "display_name": stood["git_author"]["display_name"],
                "name": name,
                "email": email,
            }
        )

        author = saved["settings"]["git_author"]
        assert (author["name"], author["email"]) == (name, email), (
            f"the author was saved as {saved['settings']['git_author']}"
        )


    def save_memory_ceiling(size):
        """And the Memory Ceiling, written the way the field on that device's
        tab in the Devices section writes it: the `config.yaml` key, read at
        every session spawn, so what a save changes is the next session rather
        than the server.

        Which is the whole reason the memory subtest can set one at all. The
        unit passes this device's default and a unit is restarted to change it;
        the key is the human's, and nothing here is restarted between the save
        and the press that reads it.
        """
        saved = settings_saved(session_memory_ceiling=size)
        ceiling = saved["settings"]["memory_ceiling"]

        assert (ceiling["size"], ceiling["size_configured"]) == (size, True), (
            f"the ceiling was saved as {ceiling}"
        )


    with subtest("the unit reaches the Tailscale daemon through its own hardening"):
        # The one part of the workbench whose subject is another daemon on the
        # same machine — and the only place the unit's hardening can be seen
        # meeting it. The crate tests put a shell script where `tailscale` goes
        # so that they need no daemon at all; what needs a VM is whether the
        # service, under `ProtectSystem`, `PrivateUsers`, an empty capability
        # bounding set and the seccomp filter, can open `tailscaled`'s socket
        # under `/run` and be answered.
        #
        # This VM's daemon is unauthenticated and on userspace networking, so
        # what it answers is a machine that has joined no tailnet. That is
        # exactly the reading worth having: `Down` carrying the daemon's own
        # `BackendState` can only have been written after the socket was opened,
        # the JSON parsed and a field read out of it. A unit that could not
        # reach through would read `Down` too — with a line naming the socket
        # instead, which is what this tells apart.
        machine.wait_for_unit("tailscaled.service")
        machine.wait_until_succeeds("test -S /run/tailscale/tailscaled.sock")
        machine.wait_until_succeeds(
            "curl -sf http://127.0.0.1:8422/api/ui/remote"
            " | grep -q 'The Tailscale daemon reports'"
        )

        reading = json.loads(
            machine.succeed("curl -sf http://127.0.0.1:8422/api/ui/remote")
        )
        assert reading["tailscale"] == "Down", (
            f"an unauthenticated daemon reads as not up: {reading}"
        )
        assert "The Tailscale daemon reports" in reading["trouble"], (
            "the reading has to be the daemon's own answer rather than a socket "
            f"the unit could not reach: {reading['trouble']!r}"
        )

        # Which is also what says `tailscale` is on the unit's `PATH` at all:
        # `path` is what that `PATH` *is* rather than something added to it, so
        # a service with no `tailscale` on it would read every machine as one
        # with nothing installed — `Absent`, and a link to the installer.
        #
        # And the press runs, which is the other half of the same reach: whether
        # a logged-out daemon takes a serve is its own business, but running
        # `tailscale serve` at all has to be something this unit can do.
        pressed = json.loads(post("/api/ui/remote/serve", {"on": True}))
        assert pressed["press"] in ("Done", "Ungranted", "Trouble"), (
            f"the press answered nothing this build knows: {pressed}"
        )
        assert "No such file or directory" not in pressed.get("trouble", ""), (
            f"the unit could not run tailscale at all: {pressed}"
        )

    with subtest("the module makes the service user Tailscale's operator"):
        # `tailscale serve` is refused for a process that is neither root nor
        # the tailnet's operator, and the daemon's answer to that is to show
        # `sudo tailscale set --operator=verkstead` and re-try on the next
        # press. A host declaring both services has nobody to show it to, so
        # the module sets it and the switch simply works.
        #
        # What `extraSetFlags` becomes is a `tailscaled-set` oneshot, and the
        # flags are in the script it runs rather than in the unit that runs it —
        # so the unit is read for what it runs and the grant is read out of
        # that.
        unit = machine.succeed("systemctl cat tailscaled-set.service")
        found = re.search(r"^ExecStart=(\S+)", unit, re.M)
        assert found, f"tailscaled-set runs nothing:\n{unit}"

        grant = machine.succeed(f"cat {found.group(1)}")
        assert "--operator=verkstead" in grant, (
            f"the service user is not Tailscale's operator:\n{grant}"
        )

        # And it was made rather than merely declared: the oneshot ran and the
        # daemon took it. Which is what makes the press above the operator's own
        # — nothing on this machine has an operator grant left to ask for, so a
        # press refused for want of one would say the grant did not land.
        result = machine.succeed(
            "systemctl show -p Result --value tailscaled-set.service"
        ).strip()
        assert result == "success", f"the grant did not take: {result}"

        assert pressed["press"] != "Ungranted", (
            "the service user is Tailscale's operator on this machine, so a "
            f"serve refused for want of that grant means it did not land: {pressed}"
        )

    with subtest("a repo under a directory the unit binds registers"):
        # Both bound paths, because they are exposed to the unit two different
        # ways: `/srv/repos` is somewhere the hardening leaves in place, and
        # `/home/bound` is under a directory it replaces with an empty tmpfs
        # and the module binds back through. A service that could not see the
        # second would answer it *missing*.
        for bound in ["/srv/repos/inside", "/home/bound/inside"]:
            committed(bound)
            outcome = register(bound)
            assert named(outcome) == "Added", f"{bound} was answered {outcome}"

    with subtest("a repo the unit was not told to bind is answered missing"):
        # The other half of `paths`: nothing admits or refuses on Verkstead's
        # behalf any more, so what a repository outside the unit's namespace
        # meets is the namespace itself. Inside it the directory is not there,
        # and *missing* is what the server says about a path that is not there
        # — the same answer a typo would get, which is the whole point.
        #
        # Under `/home` and not under `/srv`, and that matters: `ProtectHome =
        # "tmpfs"` replaces `/home` wholesale and the module binds back only
        # what it was told to, whereas `ProtectSystem = "strict"` leaves `/srv`
        # visible read-only — so a repository made under `/srv` outside `paths`
        # would register perfectly well and prove nothing.
        committed("/home/unbound/outside")

        outcome = register("/home/unbound/outside")
        assert named(outcome) == "Missing", f"/home/unbound/outside was answered {outcome}"

        # And it is genuinely the namespace rather than the repository: the same
        # directory is a real repository seen from outside the unit. As the user
        # that owns it, because git refuses to read a repository it finds under
        # somebody else — which is the very thing `committed` hands it over for.
        machine.succeed(
            "runuser -u verkstead -- git -C /home/unbound/outside rev-parse --git-dir"
        )

    # Somewhere for the agents' Sets to land. Every Set is asked from a
    # Conversation, and the base URL a session is given is what says which — so a
    # test standing in for a session has to be given the same thing.
    #
    # Against a registered Repo, which is the only kind there is; the directory
    # the CLI derives `project` and `branch` from is the agent's own working
    # directory below, and deliberately not this one.
    repos = json.loads(machine.succeed("curl -sf http://127.0.0.1:8422/api/ui/repos"))
    started = json.loads(post("/api/ui/conversations", {"repo_id": repos[0]["id"]}))
    ASKING_FROM = started["Started"]["id"]

    # The repository an agent always asks from, and which the CLI reads
    # `project` and `branch` out of by shelling out to git.
    machine.succeed(f"git -c init.defaultBranch={BRANCH} init -q {REPO}")
    machine.succeed(f"echo committed > {REPO}/tracked.txt")
    machine.succeed(f"git -C {REPO} add -A")
    machine.succeed(
        f"git -C {REPO} -c user.name=Verkstead -c user.email=vm@verkstead.invalid"
        " -c commit.gpgsign=false commit -q -m init"
    )

    with subtest("an agent's Set is answered through the API and printed by the CLI"):
        ask("first")
        first = waiting("first")

        # The Set surfaces on the Timeline of the Conversation it was asked
        # from, which is the whole of the attribution: nothing about the Set
        # says which Conversation it belongs to, only the base URL the session
        # was given. Asked of the API rather than of a page, because the page is
        # drawn in the browser and a `curl` of it is the empty document above.
        titles = [found["title"] for found in sets_on_timeline()]
        assert titles == ["Does the module hold up in a VM?"], (
            f"the Set is not on the Conversation's Timeline: {titles}"
        )

        # What the CLI derived from the working directory, rather than anything
        # the Set claimed, comes with the Set itself: the Timeline carries the
        # table of what was asked, and the document is what the pane showing it
        # fetches.
        #
        # The Diff is not among them, and nothing here asks for one: it is the
        # server's to compose now, off the Worktree of the Conversation the Set
        # was asked from — and this Conversation is a Draft, which has none.
        # `crates/server/tests/suite/sets.rs` is where that composition is proved,
        # over a Conversation that has been checked out.
        detail = machine.succeed(f"curl -sf http://127.0.0.1:8422/api/ui/sets/{first}")
        assert "vm-project" in detail, "the CLI did not derive the project"
        assert BRANCH in detail, "the CLI did not derive the branch"

        answer(first, "first-response.json")
        printed = collect("first")

        assert "The first Set came back" in printed, f"the CLI printed:\n{printed}"
        assert "Posted through the same API" in printed, f"the CLI printed:\n{printed}"
        # stdout is the Response and nothing else — the agent parses it as it
        # stands, so anything the CLI had to say has to have gone to stderr. It
        # says it as a YAML comment, which is what a merged capture stays
        # parseable through; on stdout alone there is nothing to comment.
        assert "# verkstead:" not in printed, f"the CLI printed:\n{printed}"

    with subtest("a pending Set and its waiting agent survive the service restarting"):
        ask("second")
        pending = waiting("second")

        # Stopped and started rather than restarted: with the server gone for a
        # moment the agent is certain to find it missing, and can be *seen*
        # deciding to come back. A `restart` may slip between two of its polls
        # and prove nothing. `Restart=always` does not fight an explicit stop.
        machine.succeed("systemctl stop verkstead.service")
        machine.wait_until_succeeds("grep -q retrying /root/second/log")

        machine.succeed("systemctl start verkstead.service")
        machine.wait_for_open_port(8422)

        # The Set outlived the process that took it: 204 is "still pending, come
        # back", where a database that had not survived would answer 404.
        code = status_code(f"{asking_from()}/api/v1/sets/{pending}/response?hold=0")
        assert code == "204", f"the pending Set answered {code} after the restart"

        # And so did the Set that was answered before the restart.
        machine.succeed(
            f"curl -sf '{asking_from()}/api/v1/sets/{first}/response?hold=0'"
            " | grep -q 'The first Set came back'"
        )

        # And so did the repos registered before it: a registration is a thing
        # done once and expected to hold, so a service that forgot them on a
        # restart would be one nobody could rely on.
        listed = machine.succeed("curl -sf http://127.0.0.1:8422/api/ui/repos")
        for bound in ["/srv/repos/inside", "/home/bound/inside"]:
            assert bound in listed, f"{bound} was forgotten:\n{listed}"

        # The agent did not fail when the server went away; it reconnects its
        # wait, so answering now still reaches it.
        machine.succeed("test ! -e /root/second/status")
        answer(pending, "second-response.json")
        printed = collect("second")

        assert "recovered its wait" in printed, f"the CLI printed:\n{printed}"

    with subtest("the running service makes a worktree in its data directory"):
        # Everything a grilling needs, done through the same endpoints the
        # workbench presses — so what makes the worktree is the service, from
        # inside its own hardening, and not the test reaching around it.
        #
        committed("${grillingRepo}")

        outcome = post("/api/ui/repos", {"path": "${grillingRepo}"})
        assert named(outcome) == "Added", f"${grillingRepo} was answered {outcome}"

        repos = json.loads(machine.succeed("curl -sf http://127.0.0.1:8422/api/ui/repos"))
        repo_id = next(row["id"] for row in repos if row["path"] == "${grillingRepo}")

        # The one model this account runs on, named once: it is saved with the
        # Profile and picked again with it, and the two have to agree.
        model = "claude-opus-5"

        # The account goes as every harness's does, its paths under the keys
        # the harness declares them by, with the type beside them: Claude's
        # are the pair bound over `~/.claude` and `~/.claude.json`, where
        # every other built-in declares one home. That is what
        # `ProfileAccount` is.
        saved = post(
            "/api/ui/profiles",
            {
                "name": "vm",
                "account": {
                    "agent_type": "Claude",
                    "paths": {
                        "claude_dir": "${account}/.claude",
                        "config_file": "${account}/.claude.json",
                    },
                },
                "models": [model],
            },
        )
        assert saved == '"Saved"', f"the Profile was answered {saved}"

        profiles = json.loads(
            machine.succeed("curl -sf http://127.0.0.1:8422/api/ui/profiles")
        )
        assert len(profiles) == 1, f"expected the one Profile, got:\n{profiles}"
        profile_id = profiles[0]["id"]
        assert profiles[0]["broken"] is None, (
            "the Profile's pair is named in `paths` and on disk, so the "
            f"service should be able to reach it: {profiles[0]}"
        )

        started = json.loads(post("/api/ui/conversations", {"repo_id": repo_id}))
        conversation = started["Started"]["id"]

        # Every precondition `start_grilling` checks — a Brief, and all three
        # roles settled. A Pairing is a Profile and one of its models together:
        # there is no default model anywhere, so neither half is left to be
        # assumed.
        #
        # And a git author, which is a precondition of the press rather than of
        # the Conversation: the branch this cuts carries a commit of its own
        # before anything runs in it — the clearing of whatever task list the
        # base was holding — and a press with nobody to make it as is refused
        # `NoGitAuthor`. Nothing of the machine's own gitconfig would do; who a
        # session commits as is said on the settings page, which is why it is
        # said here the same way.
        save_author("Verkstead", "vm@verkstead.invalid")

        post(
            f"/api/ui/conversations/{conversation}/brief",
            {"markdown": "Whether the packaged unit can host a sandbox."},
        )

        # And a file alongside it, while the Brief is still the human's to
        # change: the raw bytes as the body and the name in the path, which is
        # what the composer's paperclip sends. What the sandbox does with it is
        # the probe's below; what this says is that the service can write into
        # its own data directory under the unit's hardening.
        uploaded = json.loads(
            machine.succeed(
                "curl -sf -X POST --data-binary 'PNG'"
                f" http://127.0.0.1:8422/api/ui/conversations/{conversation}"
                "/attachments/${attached}"
            )
        )
        assert uploaded["Attached"]["attachment"]["name"] == "${attached}", (
            f"the file was answered {uploaded}"
        )

        # Each role is chosen on the one route, keyed by the role's own name,
        # and every pick is made inside a wrapper naming the Pairing: the body
        # is a RoleChoice, whose missing `pairing` is the picker's row that runs
        # no session at all — the review's "no review" — rather than a choice
        # nobody has made yet. Which roles there are is the Process's manifest's
        # to say (ADR-0030, *Process*), and these three are Develop's.
        pairing = {"pairing": {"profile_id": profile_id, "model": model}}
        for role in ["grilling", "implementation", "review"]:
            chosen = post(
                f"/api/ui/conversations/{conversation}/pairings/{role}", pairing
            )
            assert chosen == '"Chosen"', (
                f"the {role} pairing was answered {chosen}"
            )

        grilling = post(f"/api/ui/conversations/{conversation}/grill", {})
        assert grilling == '"Started"', f"grilling was answered {grilling}"

        # The worktree is where the design says it is — under the State
        # Directory, which is Verkstead's own, rather than inside one of the
        # directories `paths` bound. `ProtectSystem = "strict"` leaves exactly
        # that one directory writable, which is the half no crate test can ask.
        view = json.loads(
            machine.succeed(
                f"curl -sf http://127.0.0.1:8422/api/ui/conversations/{conversation}"
            )
        )
        worktree = view["worktree"]["path"]
        assert worktree.startswith("/var/lib/verkstead/worktrees/"), (
            f"the worktree is at {worktree}"
        )

        owner = machine.succeed(f"stat -c %U:%G {worktree}").strip()
        assert owner == "verkstead:verkstead", f"the worktree is owned by {owner}"

        # A checkout git made, rather than a directory that merely exists: the
        # branch is checked out in it and the repository has a record of it.
        #
        # Read off the repository rather than asked of `git worktree list`,
        # because asking would mean running git in a repository this test does
        # not own — which is the same refusal the service would meet the other
        # way round.
        machine.succeed(f"test -e {worktree}/tracked.txt")
        machine.succeed(
            f"test -d ${grillingRepo}/.git/worktrees/{worktree.rsplit('/', 1)[-1]}"
        )

    with subtest("a sandbox starts under the service's own hardening"):
        # The service's home with the machine's own credentials left lying in
        # it — a gitconfig, a gh login and a private key — none of which a
        # session has any business seeing.
        machine.succeed("mkdir -p ${home}/.config/gh")
        machine.succeed(
            "install -m 0644 /etc/verkstead-vm-test/gitconfig ${home}/.gitconfig"
        )
        machine.succeed(
            "install -m 0600 /etc/verkstead-vm-test/gh-hosts.yml"
            " ${home}/.config/gh/hosts.yml"
        )
        machine.succeed("echo 'a private key' > ${home}/.ssh-key")
        machine.succeed("chown -R verkstead:verkstead ${home}")

        # The probe unit runs `verkstead.service`'s own `serviceConfig`, so what
        # this starts is a sandbox under the hardening the server runs under. A
        # setting that stops bwrap fails here and nowhere else — the crate tests
        # run in a dev shell, which forbids none of it.
        machine.succeed("systemctl start verkstead-sandbox-probe.service")

        printed = machine.succeed(
            "journalctl -u verkstead-sandbox-probe.service --no-pager -o cat"
        )
        reported = dict(
            line.removeprefix("verkstead-probe ").split("=", 1)
            for line in printed.splitlines()
            if line.startswith("verkstead-probe ")
        )
        assert reported, f"the probe reported nothing:\n{printed}"

        # The surface, as the sandbox tests describe it — asked of the packaged
        # unit this time rather than of a dev shell.
        assert reported["worktree"] == "write", "a session commits its work"
        assert reported["git-dir"] == "write", (
            "the objects and refs a commit is written into are the Repo's"
        )
        assert reported["claude-dir"] == "write"
        assert reported["claude-config"] == "write"
        assert reported["nix"] == "read"
        assert reported["gitconfig"] == "absent", (
            "nothing of the host's git identity comes in: who a session commits as "
            "is the configured author, handed to it as GIT_CONFIG_* — which is the "
            "sandbox tests' to check, an environment variable being nothing this "
            "unit's hardening can reach"
        )
        assert reported["gh"] == "absent", (
            "and nothing of the host's gh login either: GitHub auth is the "
            "configured token, handed to a session as `GH_TOKEN`"
        )
        # The two listings come back without the separator the probe put after
        # the last entry, because the journal trims a line's trailing
        # whitespace. Nothing to work around — just what to compare against.
        assert reported["repo-holds"] == ".git", (
            "the Repo is inside as its git directory and nothing else — not the "
            f"checkout the worktree was made from: {reported['repo-holds']!r}"
        )
        assert reported["sibling"] == "absent", (
            "another repository under the same bound directory is another "
            "Conversation's"
        )
        assert reported["home"] == ".claude .claude.json .local", (
            f"everything else in the service's home is absent inside: {reported['home']!r}"
        )

        # The `gh` extension a stack is synced with, which is the one program a
        # session is given somewhere other than where the machine keeps it. The
        # `.local` above is what carries it and is the whole of why that listing
        # has a third entry: `gh` looks for an extension inside the home it runs
        # under, so the file is placed there rather than named in a variable.
        assert reported["gh-stack"] == "read", (
            "the extension is bound in read-only at the path `gh` looks in: "
            f"{reported['gh-stack']!r}"
        )
        assert reported["gh-finds-it"] == "ran", (
            "and a real `gh` inside really finds it there, which is the one "
            "thing no in-process test can ask"
        )
        assert reported["data-directory"] == "write", (
            "while the data directory it sits in stays the session's own to "
            f"write: {reported['data-directory']!r}"
        )

        # The files the human attached, read-only: `read` on a directory is a
        # listing that worked and a file that could not be created in it, which
        # is the whole of what read-only means from inside.
        assert reported["attachments"] == "read", (
            "an agent reads what was attached and cannot add to it: "
            f"{reported['attachments']!r}"
        )
        assert reported["attached"] == "read", (
            f"and cannot write the file itself either: {reported['attached']!r}"
        )
        assert reported["verkstead-holds"] == "attachments bin", (
            "and the directory of Verkstead's own holds what Verkstead put there "
            f"and nothing the machine had under that name: {reported['verkstead-holds']!r}"
        )

        # The shared build cache, which is the whole of what the module has to
        # arrange for it: a directory systemd made and the unit's hardening
        # leaves writable, and an sccache on the service's path for the server
        # to resolve and bind in. No installer action for either.
        assert reported["build-cache"] == "write", (
            "a cache a session cannot write to is no cache — `CacheDirectory` "
            "makes it and `BindPaths` says the sandbox has to see it"
        )
        assert reported["cargo-home"] == "${cacheDir}/cargo", (
            f"cargo downloads into the shared cache: {reported['cargo-home']!r}"
        )
        assert reported["wrapper"] == "/verkstead/bin/sccache", (
            "the module puts sccache on the service's path so the server "
            f"resolves one without being told: {reported['wrapper']!r}"
        )
        assert reported["sccache"] == "read", (
            "and it is bound in read-only, like the `verkstead` beside it"
        )
        assert reported["sccache-size"] == "30G", (
            f"the default nobody has typed over — the one save this test makes "
            f"is the settings page's, which says nothing of a language's size: "
            f"{reported['sccache-size']!r}"
        )

        # And the operations the hardening is what would forbid: a UTS namespace
        # with a hostname of its own, a fresh `/proc` in a pid namespace of its
        # own, a `/tmp` that is the sandbox's, the host's network, and a JIT.
        assert reported["hostname"] == "verkstead", (
            f"the sandbox took the host's hostname: {reported['hostname']}"
        )
        assert reported["tmp-holds"] == "0", (
            f"`/tmp` inside is the host's, holding {reported['tmp-holds']} entries"
        )
        assert reported["network"] == "reached", (
            "the filesystem is the boundary; the network is not"
        )
        assert reported["jit"] == "ran", (
            "`claude` is node, and node aborts where it cannot make what it wrote "
            "executable"
        )

    with subtest("the running service was delegated a cgroup subtree it can write"):
        # The first half of a Memory Ceiling, and the half only the real service
        # can answer (ADR-0032): the module says `Delegate = "memory"` and the
        # hardening beside it says `ProtectControlGroups`, and the wrong spelling
        # of the second takes the first straight back — `true` remounts the whole
        # of `/sys/fs/cgroup` read-only over the delegation, which is a server
        # that cannot so much as `mkdir` in the subtree it was handed.
        #
        # So what is read here is what the *running server* did with it, from
        # outside the unit: the subgroup it moved itself into, and `memory`
        # offered to the subtree's children. Neither is there unless every write
        # landed.
        machine.succeed("test -d ${unitCgroup}/server")
        assert "memory" in machine.succeed(
            "cat ${unitCgroup}/cgroup.subtree_control"
        ), (
            "the server offers `memory` to its subtree's children, which is what "
            "puts a `memory.max` in a session's own cgroup for it to write"
        )

        # And the server's own process really in that subgroup, which is what
        # leaves the subtree's root free to offer a controller at all: a cgroup
        # may hold processes or offer one to its children, never both.
        main = machine.succeed(
            "systemctl show -p MainPID --value verkstead.service"
        ).strip()
        assert main in machine.succeed(
            "cat ${unitCgroup}/server/cgroup.procs"
        ).split(), (
            f"the server's own process ({main}) moves out of the subtree's root "
            "as the server comes up, before it has spawned anything that would be "
            "left behind in it"
        )

        # And the policy behind the ceiling, read off the unit rather than off
        # the module: systemd's own default here is `stop`, and `stop` is what
        # ended `verkstead.service` over one session's `bun test`.
        assert machine.succeed(
            "systemctl show -p OOMPolicy --value verkstead.service"
        ).strip() == "continue", (
            "a kernel OOM kill inside this unit must not stop the unit"
        )

        # And the figure the unit passes as this device's default, read off the
        # unit for the reason the policy above is: the module's own default is
        # 8 GB, and a device with nothing in its `config.yaml` is bounded there.
        # `session_memory_ceiling` in that file is what a human sets over it, and
        # that is read at every session spawn rather than from the unit.
        assert "--session-memory-ceiling 8G" in machine.succeed(
            "systemctl cat verkstead.service"
        ), (
            "the packaged unit passes 8 GB as this device's default ceiling, so a "
            "device nobody has configured bounds a session there"
        )

    with subtest("a session that passes its memory ceiling dies alone"):
        # Swap, turned on here rather than configured into the machine, because
        # this subtest is the only thing on the box that has any use for it — and
        # because it is what makes `memory.swap.max` worth asserting rather than
        # merely reading back.
        #
        # There is more of it than the runaway wants past its ceiling, which is
        # the whole point of the figure: a session that could reach swap would
        # push its pages out and *finish*, so the kill below is the kernel
        # refusing this cgroup swap rather than the machine simply not having
        # any. It is also the half of the incident the Annex's journal has
        # nothing to say about — where no kill came in time, the VM thrashed its
        # swap and stopped answering, and by then nothing was being written down.
        machine.succeed("fallocate -l ${toString swap} /swapfile")
        machine.succeed("chmod 0600 /swapfile")
        machine.succeed("mkswap /swapfile")
        machine.succeed("swapon /swapfile")
        free = int(
            machine.succeed("awk '/^SwapFree:/ { print $2 }' /proc/meminfo").strip()
        )
        assert free * 1024 > ${toString (runaway - ceiling)}, (
            f"the machine has {free} kB of swap free, which has to be more than "
            "the runaway wants past its ceiling for its death to say anything"
        )

        # Started with `systemctl start`, which waits for a `oneshot` to finish —
        # and not `succeed`, because what this is about is a unit that has had
        # something of it OOM-killed. `OOMPolicy` is what decides whether that is
        # a unit that failed, and the assertion on it is below rather than in the
        # exit status of this line.
        machine.execute("systemctl start verkstead-ceiling-probe.service")

        printed = machine.succeed(
            "journalctl -u verkstead-ceiling-probe.service --no-pager -o cat"
        )
        bounded = dict(
            line.removeprefix("verkstead-ceiling ").split("=", 1)
            for line in printed.splitlines()
            if line.startswith("verkstead-ceiling ")
        )
        assert bounded, f"the ceiling probe reported nothing:\n{printed}"

        # The subtree, under the unit's own hardening: writable, and arranged the
        # way the server arranges one.
        assert bounded["arranged"] == "yes", (
            "the delegated subtree is writable under this unit's hardening: "
            f"{printed}"
        )
        assert bounded["opened"] == "yes" and bounded["beside"] == "yes", (
            f"two session cgroups opened under it: {printed}"
        )

        # The three keys, read back off the kernel rather than echoed: an
        # unaccepted write is an error, so what is in these files is the kernel's
        # own word for what this cgroup may do.
        assert bounded["max"] == "${toString ceiling}", (
            f"the ceiling is written on the session's own cgroup: {bounded['max']}"
        )
        assert bounded["swap"] == "0", (
            "nothing of a session ever reaches swap, whatever the machine has: "
            f"{bounded['swap']}"
        )
        assert bounded["group"] == "1", (
            "the kernel kills every process in the cgroup together rather than "
            f"whichever of them was fattest: {bounded['group']}"
        )

        # The kill itself, which is the whole of what the runaway's exit status
        # says: 137 is SIGKILL, what the kernel's own out-of-memory killer sends,
        # and a `0` here would be a runaway that ran four times past its ceiling,
        # with the swap above to spare, and was never stopped.
        assert bounded["runaway"] == "137", (
            "a session that allocates past its ceiling is killed: it exited "
            f"{bounded['runaway']}"
        )

        # And whose kill it was, which is the one thing the exit status cannot
        # say: `oom_group_kill` is the kernel reporting that it killed this cgroup
        # as a whole. It is also what tells a Memory Kill from every other way a
        # session dies by signal.
        events = dict(zip(*[iter(bounded["events"].split())] * 2))
        assert int(events["oom_kill"]) >= 1 and int(events["oom_group_kill"]) >= 1, (
            f"the kernel's own account of the kill: {bounded['events']}"
        )

        # *Alone*, which is the whole of the point: the second session beside it
        # and the process standing in for the server both carried on, and the
        # unit was not stopped over the kill.
        assert bounded["beside-alive"] == "yes", (
            "a second session running at the same time keeps running"
        )
        assert bounded["server-alive"] == "yes"
        assert bounded["beside-kept"] == "yes", (
            "and its cgroup is left exactly where it was"
        )
        result = machine.succeed(
            "systemctl show -p Result --value verkstead-ceiling-probe.service"
        ).strip()
        assert result == "success", (
            "the unit is not stopped over a kill inside it — which at systemd's "
            f"own `OOMPolicy` default reads `oom-kill` instead: {result}"
        )

        # And the cgroup goes when the session does.
        assert bounded["torndown"] == "yes", (
            "a session's cgroup is removed when the session ends"
        )

        # The real service, through all of it: still running, and still
        # answering. Which is what the incident this answers did not leave
        # standing.
        machine.succeed("systemctl is-active --quiet verkstead.service")
        machine.succeed("curl -sf http://127.0.0.1:8422/api/v1/health")
        machine.succeed("swapoff /swapfile")

    with subtest("a session the kernel kills for memory is carried on, and the third stops the run"):
        # The other half of ADR-0032, and the half the probe above cannot be
        # asked about at all: what the *server* does when the kernel takes a
        # session away. The crate tests stage the fact onto a session's ending
        # row by hand, a dev shell being delegated no cgroup to make a real kill
        # in — so this is the one place the whole of it runs, from the kernel's
        # own count through the reap, the Notice, the carry-on and the brake.
        #
        # Real sessions under the real unit, and what they run is the `claude`
        # on this machine's system profile — see `harness`. What they say they
        # were given comes back through the shared build cache, that being the
        # one directory a session may write that this test can read.
        machine.succeed("install -d -o verkstead -g verkstead -m 0755 ${channel}")

        # The ceiling, written where a human writes one: the `config.yaml` key,
        # which is read at every session spawn. So this is in force for the
        # presses below with nothing restarted — and the 8 GB the unit passes,
        # asserted further up, is what it is being written over.
        #
        # In bytes, which is one of the figures that key takes, so that the
        # number read back off `memory.max` below is the same number this
        # names. What becomes of `8 GB`, `8G` and `8192M` is the grammar's own
        # to answer and the crate tests'.
        save_memory_ceiling("${toString ceiling}")

        # Two Conversations, both of them an Investigate: one session with one
        # job is the shortest run there is with a driver behind it, so it wants
        # one Pairing rather than three and has no Question Set to answer before
        # anything starts. Off a Repo registered further up.
        repos = json.loads(machine.succeed("curl -sf http://127.0.0.1:8422/api/ui/repos"))
        inside = next(row["id"] for row in repos if row["path"] == "/srv/repos/inside")


        def an_investigation(question):
            """A Conversation with one session to come, pressed: the Pairing, the
            Process, the Brief and the start, and nothing else is wanted."""
            started = json.loads(post("/api/ui/conversations", {"repo_id": inside}))
            conversation = started["Started"]["id"]

            chosen = post(
                f"/api/ui/conversations/{conversation}/pairings/implementation",
                {"pairing": {"profile_id": profile_id, "model": model}},
            )
            assert chosen == '"Chosen"', f"the Pairing was answered {chosen}"

            picked = post(
                f"/api/ui/conversations/{conversation}/process",
                {
                    "process": {
                        "plugin": "53f22a43-806b-4019-8798-c014fa9a0239",
                        "id": "investigate",
                    }
                },
            )
            assert picked == '"Picked"', f"the Process was answered {picked}"

            post(
                f"/api/ui/conversations/{conversation}/brief", {"markdown": question}
            )

            opening = post(f"/api/ui/conversations/{conversation}/grill", {})
            assert opening == '"Started"', f"the press was answered {opening}"

            return conversation


        def live_cgroups():
            """Every session cgroup under the unit's own that holds a process,
            which is every session running on this box — read from outside the
            unit, where `ProtectControlGroups` is not in the way."""
            return [
                found
                for found in machine.succeed(
                    "ls -d ${unitCgroup}/session-* 2>/dev/null || true"
                ).split()
                if machine.succeed(f"cat {found}/cgroup.procs").strip()
            ]


        # The session that has to still be there at the end, started first and
        # left standing. *Alone* is a claim about everything a kill did not
        # touch, and another Conversation's session running through all three of
        # them is the whole of it — the probe above proves the same thing of two
        # cgroups it made itself, and this proves it of two real sessions under
        # the real server. The file is what tells this session from the run's,
        # and it goes as soon as the session is standing.
        machine.succeed("touch ${channel}/beside")
        beside = an_investigation("Something else, which nobody is to interrupt.")
        machine.wait_until_succeeds("test -e ${channel}/at-beside")
        machine.succeed("rm -f ${channel}/beside")

        standing_beside = live_cgroups()
        assert len(standing_beside) == 1, (
            f"expected the one session to be standing beside the run: {standing_beside}"
        )

        # And the Conversation whose sessions are the ones that run out.
        investigation = an_investigation(
            "What does a session do when it runs out of memory?"
        )


        def said_by_the_sessions():
            """What the sessions of this run have reported, keyed by which launch
            said it: `2.primed` is whether the second one was told why the first
            one went."""
            printed = machine.succeed("cat ${channel}/report 2>/dev/null || true")

            return dict(
                line.removeprefix("verkstead-session ").split("=", 1)
                for line in printed.splitlines()
                if line.startswith("verkstead-session ")
            )


        def standing(launch):
            """Wait for launch `launch` to reach its gate, which is a session
            running with nothing allocated yet."""
            machine.wait_until_succeeds(f"test -e ${channel}/at-{launch}")


        def let_go(launch):
            """And let it have the memory, which is what kills it."""
            machine.succeed(f"touch ${channel}/go-{launch}")


        # The first session, standing still inside the cgroup the server made
        # for it — which is the one moment the cgroup can be read, a session's
        # own going with the session.
        #
        # **This is the assertion a hardening change would fail.** `Delegate`
        # says the unit may write its own subtree and `ProtectControlGroups`
        # can take that straight back; a server that could not write these three
        # files runs every session with no ceiling and says so only in its log.
        # So they are read back off the kernel here, on a real session's own
        # cgroup, rather than inferred from the kill below.
        standing(1)

        live = [found for found in live_cgroups() if found not in standing_beside]
        assert len(live) == 1, (
            f"expected the runaway to be in a cgroup of its own: {live}"
        )

        cgroup = live[0]
        assert machine.succeed(f"cat {cgroup}/memory.max").strip() == "${toString ceiling}", (
            "the ceiling the key names is on the session's own cgroup, so the "
            "delegated subtree really was writable under this unit's hardening"
        )
        assert machine.succeed(f"cat {cgroup}/memory.swap.max").strip() == "0", (
            "and nothing of the session can reach swap"
        )
        assert machine.succeed(f"cat {cgroup}/memory.oom.group").strip() == "1", (
            "and the kernel kills the cgroup as a whole rather than whichever "
            "of its processes was fattest"
        )

        reported = said_by_the_sessions()
        assert reported["1.resumed"] == "no", (
            f"the first session of a run opens a conversation: {reported}"
        )
        assert reported["1.primed"] == "no", (
            "and is told nothing about a ceiling, there being nothing yet to "
            f"tell it: {reported}"
        )

        # And then it is let have the memory. From here nothing is pressed: the
        # kill is not a restart and nobody is at this terminal, so what starts
        # the session after it is the server reading the kernel's own count at
        # the reap.
        let_go(1)

        # The second session, which is the carry-on (ADR-0030, amended by
        # ADR-0032). Two things about it, and they are the whole of what the
        # amendment is for: it is the harness's own conversation resumed rather
        # than a fresh prime that could set the agent a different job, and it was
        # told what stopped the one before it, naming the figure.
        standing(2)

        reported = said_by_the_sessions()
        assert reported["2.resumed"] == "yes", (
            "the harness is told to resume the conversation the kernel killed, "
            f"rather than being opened on a fresh one: {reported}"
        )
        assert reported["2.primed"] == "yes", (
            "and it is primed with the ceiling it passed, which is the one thing "
            f"a carried session is told about why it stopped: {reported}"
        )

        # And the human is told in a Notice rather than a stop: nothing is
        # waiting on them, the Conversation having already started again.
        carried = [
            notice["html"]
            for notice in notices(investigation)
            if "ran out of memory and the kernel ended it" in notice["html"]
        ]
        assert len(carried) == 1, f"the one kill, said once: {carried}"
        assert "ceiling of ${ceilingSaid}" in carried[0], (
            f"the figure it passed, as this device set it: {carried[0]!r}"
        )
        assert "nothing waiting on you" in carried[0], (
            f"and that this is not a Conversation to come and look at: {carried[0]!r}"
        )
        assert opened(investigation)["blocked_on"] is None, (
            "which is the whole of what makes it a Notice: a Conversation "
            "carrying on is not one waiting on a press"
        )

        # The second kill, and the third session — the second carry-on, which is
        # a fair second chance and the last one there is.
        let_go(2)
        standing(3)
        let_go(3)

        # And the brake. Three in an unbroken row is the evidence that the agent
        # is not narrowing anything, and what is on the other side of carrying on
        # again is an account spent overnight on one command.
        machine.wait_until_succeeds(
            "curl -sf"
            f" http://127.0.0.1:8422/api/ui/conversations/{investigation}"
            " | grep -q 'all ran out of memory'"
        )

        view = opened(investigation)
        brake = next(
            event["Notice"]
            for event in view["timeline"]
            if "Notice" in event and "all ran out of memory" in event["Notice"]["html"]
        )

        assert "The last 3 sessions all ran out of memory" in brake["html"], (
            f"the stop says it kept happening, and how many times: {brake['html']!r}"
        )
        assert "ceiling of ${ceilingSaid}" in brake["html"], (
            f"against what figure: {brake['html']!r}"
        )
        assert "Verkstead has stopped" in brake["html"], (
            "and that Verkstead is what pulled up, which is the first thing "
            f"somebody deciding what to do next needs: {brake['html']!r}"
        )
        assert view["blocked_on"] == brake["id"], (
            "and the badge points at it, which is what makes this a Conversation "
            "waiting on the human rather than one being carried on"
        )
        assert not view["stopped_by_hand"], (
            "nobody pressed Stop: this is Verkstead's own decision"
        )

        carried_on = [
            notice["html"]
            for notice in notices(investigation)
            if "Verkstead is carrying the conversation on" in notice["html"]
        ]
        assert len(carried_on) == 2, (
            "with two carry-ons behind it and no third — the brake says the carrying "
            f"on is what has stopped, which is not one of them: {carried_on}"
        )

        # And nothing was launched behind the stop, which is the loop itself
        # being over: a fourth session would be at a gate by now.
        machine.sleep(5)
        machine.fail("test -e ${channel}/at-4")
        assert machine.succeed("cat ${channel}/launches").strip() == "3", (
            "three sessions, and the third of them is the last"
        )

        # The service through all three of them: never stopped over a kill
        # inside it, which at systemd's own `OOMPolicy` default is what ended
        # `verkstead.service` over one Conversation's `bun test`.
        result = machine.succeed(
            "systemctl show -p Result --value verkstead.service"
        ).strip()
        assert result == "success", f"the unit was stopped over the kills: {result}"
        machine.succeed("systemctl is-active --quiet verkstead.service")
        machine.succeed("curl -sf http://127.0.0.1:8422/api/v1/health")

        # And *alone*, which is what the session standing beside the run was
        # started for: it ran in a cgroup of its own through all three kills and
        # is running in it still, its Conversation never stopped over somebody
        # else's and never told a word about one. The three that were killed left
        # nothing of their own behind.
        still = live_cgroups()
        assert still == standing_beside, (
            "the cgroups of the three killed sessions are gone and the one "
            f"beside them is exactly where it was: {still}"
        )

        untouched = opened(beside)
        assert untouched["blocked_on"] is None, (
            "the Conversation beside the run is not waiting on anything: nothing "
            "of a kill in another cgroup reached it"
        )
        assert not [
            notice
            for notice in notices(beside)
            if "ran out of memory" in notice["html"]
        ], "and nothing of one was written on its Timeline either"

        # Then it is let go, and waited for: the channel is taken away below, and
        # a session still watching for its gate inside it would be one watching a
        # path that is not there any more. Its cgroup emptying is what says it
        # has gone — `cgroup.procs` reads empty, or the directory has been torn
        # down with the session, and either answers the same thing.
        machine.succeed("touch ${channel}/go-beside")
        machine.wait_until_fails(f"grep -q . {standing_beside[0]}/cgroup.procs")

        # And the last of the three things that went wrong: the way back in ran
        # the same test again. A stop Verkstead decided on is one a restart does
        # not pick up, so the server is restarted here and the Conversation has
        # to be exactly where the brake left it.
        #
        # The channel goes first, so that a session which did start would say a
        # word and finish rather than running away again — what is being read is
        # whether one started at all, and a fourth Capture on this Timeline is
        # what would say so.
        machine.succeed("rm -rf ${channel}")
        machine.succeed("systemctl restart verkstead.service")
        machine.wait_until_succeeds("curl -sf http://127.0.0.1:8422/api/v1/health")
        machine.sleep(5)

        view = opened(investigation)
        assert view["blocked_on"] == brake["id"], (
            "the Conversation is still stopped on the brake's own Notice, which "
            "is what keeps the restart loop from starting again"
        )
        assert len([event for event in view["timeline"] if "AgentOutput" in event]) == 3, (
            "and the three sessions it ran are all of them: the one that was "
            "killed, and the two it was carried on into"
        )
  '';
}
