# Verkstead as a systemd service: the server under its own user, with the CLI on
# every user's `PATH` so an agent working on the box can just call `verkstead`.
#
# The package is the flake's, so the module is a function of it rather than of
# `pkgs` — nothing here is in nixpkgs to be found by name.
self:

{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.services.verkstead;

  # systemd creates and owns this, and it is what the server is given as its
  # Data Directory: the database and everything else Verkstead makes live in it.
  # Named once because the sandbox, the working directory and `--data-dir` all
  # say it.
  stateDir = "/var/lib/verkstead";

  # And what the server is given as its shared Rust build cache: one directory
  # every sandboxed session downloads its crates and compiles its dependencies
  # into. systemd creates and owns it, and it survives a restart with everything
  # in it; the server would otherwise put it under the service's home, which is
  # not where a cache belongs on a packaged install.
  #
  # Named once because `CacheDirectory`, `BindPaths` and the flag all say it.
  cacheDir = "/var/cache/verkstead";

  # Whether the home is Verkstead's own to make. Under the state directory it
  # is: systemd creates it and hands it over. Anywhere else it is the human's,
  # and something that already exists.
  homeIsOurs = lib.hasPrefix "${stateDir}/" "${cfg.home}";

  # The port out of `peerListen`, which is the whole of what the firewall rule
  # below is made of: the address half says which interfaces the server binds
  # and means nothing to a firewall, and moving the listener has to move the
  # rule with it rather than leaving 8423 open onto nothing.
  #
  # Split from the right, so that an IPv6 address written `[::]:8423` gives up
  # its port rather than its first colon.
  peerPort = lib.toInt (lib.last (lib.splitString ":" cfg.peerListen));

  # And the port mDNS is spoken on, which is nobody's to choose: RFC 6762 says
  # 5353, so this is a constant rather than an option — a discovery on the port
  # next door would be heard by nothing.
  #
  # The other half of the rule below. Verkstead advertises itself there so that
  # a Verkstead on the same LAN can find it without anybody typing an address,
  # and a host that firewalled the multicast would be one that advertised into a
  # wall.
  mdnsPort = 5353;
in

{
  options.services.verkstead = {
    enable = lib.mkEnableOption "Verkstead, through which coding agents put questions to a human" // {
      description = ''
        Whether to run the Verkstead server as a system service, with the CLI on
        every user's `PATH`.

        The workbench listener binds the loopback interface and speaks plain
        HTTP — the peer listener beside it is another matter, and has
        {option}`peerListen` and {option}`openFirewall` below to itself.
        Reaching the web UI from a phone means HTTPS, which is
        `tailscale serve --bg 8422`'s job in front of it — and that is the
        **Remote access** section of the workbench settings rather than a
        command anybody runs here, on a host where
        {option}`services.tailscale.enable` is on. This module puts `tailscale`
        on the service's own `PATH` and makes the service user Tailscale's
        operator, which is the whole of what that section needs to work; joining
        the tailnet in the first place stays the host's own business.
      '';
    };

    package = lib.mkOption {
      type = lib.types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.verkstead;
      defaultText = lib.literalExpression "verkstead.packages.\${system}.verkstead";
      description = ''
        The Verkstead package to run. One derivation carries both halves: the
        server this service starts and the CLI it puts on `PATH`.

        The default is the released binary, downloaded — so a host that imports
        this module needs no Rust toolchain and `nixos-rebuild` does not turn
        into a workspace compile. Building from the flake's own tree instead is
        `verkstead.packages.''${system}.verkstead-source`, which is what
        `nix flake check` proves.

        Until Verkstead's first release the two are the same thing: with the
        release manifest still empty there is nothing to download, so the
        flake hands out the source build under both names.
      '';
    };

    listen = lib.mkOption {
      type = lib.types.str;
      default = "127.0.0.1:8422";
      example = "0.0.0.0:8422";
      description = ''
        Address and port the server binds, as `VERKSTEAD_LISTEN`.

        The default is the server's own: loopback, which is what
        `tailscale serve` proxies to. Binding a tailnet address instead reaches
        other devices directly, but over plain HTTP — which rules out the push
        notifications, since a service worker needs a secure context. That is
        what the `tailscale serve` proxy is for.

        The CLI's own default is `http://127.0.0.1:8422`, so a host that changes
        the port here has to set `VERKSTEAD_SERVER` for the agents alongside it.
      '';
    };

    peerListen = lib.mkOption {
      type = lib.types.str;
      default = "0.0.0.0:8423";
      example = "[::]:8423";
      description = ''
        Address and port the peer listener binds, as `--peer-listen` — the
        second listener, and the one other devices dial.

        Every interface by default, where {option}`listen` above is the
        loopback: the device calling this one may be on the LAN or on the
        tailnet, and neither of those is the loopback. What stands in front of
        it is not the address but the handshake — it presents this device's own
        certificate, asks the caller for one, and answers nothing but the
        identity endpoint to a caller this device's cluster does not hold.

        Two Verksteads on one machine want a port each here, as they want a
        {option}`listen` each: an address somebody else is already on refuses
        the start rather than coming up with half a server. Moving it moves the
        firewall rule below with it.
      '';
    };

    advertising = lib.mkOption {
      type = lib.types.bool;
      default = true;
      example = false;
      description = ''
        Whether this host says what it is on the LAN, so that another Verkstead
        on the same one finds it without anybody typing an address.

        What it puts on the wire is an mDNS advertisement of
        `_verkstead._tcp.local`, carrying this device's id, the machine's
        hostname, the word for its operating system and the port
        {option}`peerListen` named — which is the whole of what the other
        machine needs to reach this one. Turning it off passes
        `--no-advertising`, and then no other Verkstead can find this host and
        it is linked only by an address somebody types.

        On, for the reason {option}`openFirewall` below is on: a discovery
        nothing can hear is a feature that silently does not work, with nothing
        on either machine saying why. Off is for a LAN that is not the human's
        alone — a hostname, an operating system and a device id is more than
        some networks are worth telling.

        It is the advertising half: what it turns off is what other machines
        hear of this one, and not this one's own listening. Opening the Remote
        access pane on a host with it off still puts a query for
        `_verkstead._tcp.local` on the LAN, which says that something here is
        looking for Verksteads and nothing about what it is.
      '';
    };

    openFirewall = lib.mkOption {
      type = lib.types.bool;
      default = true;
      example = false;
      description = ''
        Whether to open {option}`peerListen`'s port on this host's firewall,
        and UDP 5353 beside it.

        On, because a peer listener nothing can reach is a linking that cannot
        happen. A NixOS host firewalls by default, so a module that left this
        shut would ship a feature that silently does not work: the device
        dialling in would time out, and nothing on either machine would say
        why.

        5353 is mDNS, which is how the two machines find each other in the
        first place — see {option}`advertising`. It is opened whether or not
        this host advertises, because the answers to this host's *own* browsing
        arrive there too: a host that only listens still has to be able to hear.

        Those two and nothing else. The workbench's own port stays shut — what
        reaches it from another device is `tailscale serve` on the tailnet
        rather than anything arriving on this machine's LAN.

        Turn it off on a host that says its open ports somewhere of its own,
        and open the peer port there instead.
      '';
    };

    home = lib.mkOption {
      type = lib.types.path;
      default = "${stateDir}/home";
      defaultText = lib.literalExpression ''"${stateDir}/home"'';
      description = ''
        The home directory the service runs with, as `HOME`, and what `~` means
        inside a session's sandbox.

        Nothing is read out of it and nothing of it is mounted into a sandbox.
        Credentials and identity are said rather than found: the GitHub token is
        `github_token` in `secrets.yaml` in the service's data directory, and who
        a commit is by is `git_author` in `config.yaml` beside it. Each reaches a
        session in its environment — `GH_TOKEN`, and git's own `GIT_CONFIG_*` —
        so there is nothing to provision here, and a credential left in this
        directory stays outside every sandbox.

        Said outright because systemd would otherwise derive it from the
        `verkstead` user's passwd entry, which is `/var/empty`: a home that is
        not writable is one a tool with a cache of its own trips over.

        The default is a directory under the state directory, which systemd
        creates and hands over. Pointing this at a human's own home works too, as
        long as the `verkstead` user can read it; it is bound in read-only, so it
        has to exist.

        Read-only is the whole of what naming one here buys, so an agent account
        kept under it that a session has to write — `~/.claude`, say — is named
        in `paths` as well. See that option.
      '';
    };

    shell = lib.mkOption {
      type = lib.types.shellPackage;
      default = pkgs.bash;
      defaultText = lib.literalExpression "pkgs.bash";
      example = lib.literalExpression "pkgs.fish";
      description = ''
        The login shell the `verkstead` service user gets, and so the shell a
        Conversation's **Terminal** comes up in.

        A terminal runs the shell the server's own user has in passwd, and a
        system user is given `nologin` unless something says otherwise — so
        without this every terminal on a packaged install would fall back to
        `/bin/sh`. Switching it is one line: `shell = pkgs.fish;`, or zsh, or
        whatever you type in yourself.

        It is the only place the terminal's shell is configured. Verkstead has
        no setting of its own for it: the shell a machine's user gets is said in
        the machine's own user configuration, and a second place to say it would
        be a place for the two to disagree.

        Nothing else about the service uses it. The unit's own `ExecStart` is
        the binary rather than a shell, so this changes what a human types into
        and nothing about what the server runs.
      '';
    };

    paths = lib.mkOption {
      type = lib.types.listOf lib.types.path;
      default = [ ];
      example = lib.literalExpression ''[ "/home/you/src" "/home/you/.claude" ]'';
      description = ''
        The directories bound read-write into the service's namespace: the
        repositories it is to work in and the agent accounts it is to run under,
        alike.

        This says nothing to Verkstead. `ProtectHome = "tmpfs"` and
        `ProtectSystem = "strict"` hide everything the unit is not told to bind,
        so the server sees this list and the state directory and nothing else of
        the machine — but what it sees is a namespace rather than a boundary,
        and the server is never told the list exists. Inside it, every path
        Verkstead is given is treated alike.

        Which is why there is no minimum and nothing to assert: a build naming
        none of them is a legal build, and what it comes up as is a workbench
        with nowhere yet to point at. There is no default and no scan either —
        guessing at what a machine's owner meant to expose is not a guess worth
        making.

        A path this does not name is not there as far as the service is
        concerned, and a Repo or an account under one is answered *missing*,
        exactly as a path that genuinely is not there would be.

        Bind mounts rather than `ReadWritePaths`, because a directory under
        `/home` is one `ProtectHome` has already replaced with an empty tmpfs: a
        path merely permitted under one is a path that is not there to permit.

        The `home` option below is bound in too, and read-only — so an agent
        account kept under it that a session has to *write*, which is every
        Claude account, is named here as well. That is the one composition worth
        saying outright: naming it as the home does not make it writable. A
        Claude session is given a root of Verkstead's own rather than the
        account whole, but its login, its memory and its transcripts are still
        written into the account's `.claude`. And what it changed in its copy of
        `.claude.json` is merged back by a rename beside that file, which a
        read-only home refuses: that merge is logged and skipped, and the
        session runs as normal.
      '';
    };

    sandboxBinds = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = lib.literalExpression ''
        [
          "/var/cache/shared"
          "/var/cache/verkstead-node"
        ]
      '';
      description = ''
        Extra read-write directories every sandboxed session gets, as
        `--sandbox-bind`. Each is one absolute path, and every session gets
        every one of them.

        A Rust build cache is not one of them any more: the server gives every
        sandbox one of its own at `/var/cache/verkstead`, with sccache on this
        service's path to compile through, and the switch that turns it off is
        in the workbench settings. Nothing here has to be set for it.

        This is the Sandbox Configuration. A session otherwise sees its own
        worktree, its Repo's git directory and its Agent Profile's claude pair
        and nothing else of the machine, so each entry here is a hole in that
        boundary — which is why one that is not there refuses startup rather
        than being skipped for the session that wanted it.

        The workbench settings say binds too, in the same grammar, and a
        session gets the union of the two. Those are saved into `config.yaml`,
        re-read at every spawn and never fatal. Under this module they are still
        bounded by what is written here: the unit's namespace holds the paths
        these options name and nothing else, so a bind typed into the settings
        page is saved, reported on the page as one the server cannot see, and
        does nothing until it is named here as well.

        Each is bound into the service's own sandbox, for the reason the
        `paths` above are: the hardening leaves nothing but the state directory
        reachable, and a directory the service cannot see is not one it can hand
        to a session.
      '';
    };

    sessionMemoryCeiling = lib.mkOption {
      type = lib.types.str;
      default = "8G";
      example = "20G";
      description = ''
        How much memory one session may take before the kernel ends it: this
        machine's memory ceiling, passed as `--session-memory-ceiling`
        (ADR-0032).

        A number of bytes, or a figure with `k`, `M`, `G` or `T` after it — `8G`,
        `8 GB`, `8192M`. Each session is launched into a cgroup of its own with
        this written on it as `memory.max`, with swap denied and the kernel told
        to kill every process in that cgroup together, and its `/tmp` is sized at
        the same figure. So a session that passes it dies whole and alone, and
        the server, every other session and the machine carry on.

        8 GB is big enough for the builds a coding agent really runs and small
        enough that several of them together do not trouble a 47 GB box. Set it
        to suit this machine's RAM: a host generating the flake for its Annex
        passes that box's own figure here, the ceiling being a fact about the
        machine rather than about the work.

        This is the default rather than the figure. `session_memory_ceiling` in
        `config.yaml` is what the human sets over it from the workbench settings,
        read at every session spawn so a change applies to the next session
        without this service being restarted.

        A figure that is not a size refuses startup rather than falling back,
        which is the failure to have: a unit that quietly bounded every session
        at 8 GB over a typo is one that nothing on the machine says so.
      '';
    };

    updateCheck = lib.mkOption {
      type = lib.types.bool;
      default = true;
      example = false;
      description = ''
        Whether the server asks GitHub, once a day, whether a newer Verkstead has
        been released — and shows the Update Notice in the web UI when one has.

        Nothing is ever installed on anyone's behalf either way: the Notice is a
        banner linking the updating instructions. Turning it off passes
        `--no-update-check`, and then no task runs and no request is made — the
        one thing this service says to anywhere but the push services.
      '';
    };
  };

  config = lib.mkIf cfg.enable {
    # No assertion on `paths`. It bounded nothing but this unit's own namespace
    # even when it was a boundary, and now that Verkstead is never told about it
    # a build naming none of them is a workbench with nowhere yet to point at
    # rather than one that cannot work.

    # The binary lands on `PATH`, for a human at a terminal: `verkstead serve
    # --help` is how they find out what this unit is passing it, and `verkstead
    # ask` is there for an agent working outside Verkstead. A session inside a
    # Sandbox asks with the running server's own image instead, bound in ahead of
    # this one, so the two halves of an ask are always the same build.
    #
    # And bubblewrap beside it, which is here as well as on the unit's `path`
    # below. The two are different questions: the unit's `path` is what the
    # server can *run*, and the system profile is what the onboarding wizard can
    # *see* — it resolves every dependency row on the `PATH` a Sandbox gets
    # (`LINUX_PATH` in `crates/server/src/sandbox.rs`), which starts at
    # `/run/current-system/sw/bin` and never names a unit's own. A module
    # install with bwrap on the unit alone was a wizard reporting no sandbox on
    # a machine whose sessions sandboxed perfectly, and holding its first step
    # there for good.
    environment.systemPackages = [
      cfg.package
      pkgs.bubblewrap
    ];

    # The operator grant, made by the host rather than asked for on the page.
    #
    # `tailscale serve` is refused for a process that is neither root nor the
    # tailnet's operator, and Verkstead runs as neither: the daemon's answer to
    # that is to show `sudo tailscale set --operator=verkstead` and re-try on
    # the next press. On a host that is already declaring both services there
    # is nobody left to show it to — the two facts are in the same file — so it
    # is set here and the switch simply works.
    #
    # `services.tailscale.extraSetFlags` is what runs it: nixpkgs turns a
    # non-empty list into a `tailscaled-set` oneshot that runs `tailscale set`
    # after the daemon. Merged rather than assigned, so a host with flags of its
    # own keeps them.
    services.tailscale.extraSetFlags = lib.mkIf config.services.tailscale.enable [
      "--operator=verkstead"
    ];

    # The one port this host has to answer on for another device to reach it.
    # A rule rather than an instruction in a manual: a NixOS host firewalls by
    # default, and a linking that times out on a shut port looks from both ends
    # like a Verkstead that is simply not there.
    #
    # A list option, so this is merged with what the host and every other
    # module say rather than replacing it; `optionals` is what leaves a host
    # that turned the option off with nothing of ours in that list at all.
    #
    # The workbench's own port is not here and is not to be added: what reaches
    # it from another device is `tailscale serve` on the tailnet, and its socket
    # speaks plain HTTP to whoever opens it.
    networking.firewall.allowedTCPPorts = lib.optionals cfg.openFirewall [ peerPort ];

    # And the multicast the two machines find each other over, which is UDP and
    # is a port of nobody's choosing — see `mdnsPort` above. Opened with the peer
    # port rather than with `advertising`: what arrives here is an answer to this
    # host's own browsing as much as a query about its advertisement, so a host
    # that says nothing about itself and only looks for others still needs it.
    networking.firewall.allowedUDPPorts = lib.optionals cfg.openFirewall [ mdnsPort ];

    users.users.verkstead = {
      isSystemUser = true;
      group = "verkstead";
      description = "Verkstead server";

      # What a Conversation's Terminal comes up in: the server reads its own
      # user's login shell out of passwd, and this is what puts one there — a
      # system user's would otherwise be `nologin`, which a terminal cannot run
      # and falls back to `/bin/sh` from. See the `shell` option.
      shell = cfg.shell;
    };
    users.groups.verkstead = { };

    systemd.services.verkstead = {
      description = "Verkstead — questions from coding agents to a human";
      wantedBy = [ "multi-user.target" ];
      after = [ "network.target" ];

      # What the server itself has to be able to run. bwrap is every session's
      # sandbox, and it is here rather than in the package's own wrapper because
      # it is the server that spawns one — the CLI half of the same binary has
      # no use for it, and there are systems the package builds for that have no
      # bwrap to offer. It is in `environment.systemPackages` as well, and for a
      # different reason: what the wizard's sandbox row looks at is the `PATH` a
      # Sandbox gets rather than this one — see that list above.
      #
      # `gh` is how Verkstead reaches GitHub itself: the pull request a finish
      # step opened, and what is on it. It runs as whoever the service's home is
      # logged in as — there is no token here and no GitHub App — so a unit whose
      # home has never run `gh auth login` will say so on the Timeline rather
      # than move a Conversation into Wrapping.
      #
      # `sccache` is what the shared Rust build cache compiles through. It is on
      # the service's path rather than named by a flag because that is where the
      # server looks for it: it resolves one at startup and binds it into every
      # sandbox read-only. Without it the cache is still a cache — the crate
      # downloads are shared — so the server says so in the log and carries on,
      # but on a module install it never has to.
      #
      # And `tailscale`, which is the whole of what the **Remote access**
      # section runs: `tailscale status --json` to read this machine, and
      # `tailscale serve` to put its tailnet name in front of the workbench.
      # `path` is what the unit's `PATH` *is* rather than something added to it,
      # so a section that has no `tailscale` to run reads every machine as one
      # with none installed — which would be a lie on a host that is on a
      # tailnet.
      #
      # Only where the host has Tailscale on, and the host's own package rather
      # than `pkgs.tailscale`: a machine that has not turned it on has none, and
      # a section saying so with a link to the installer is exactly right there.
      path = [
        pkgs.bubblewrap
        pkgs.gh
        pkgs.sccache
      ]
      ++ lib.optional config.services.tailscale.enable config.services.tailscale.package;

      serviceConfig = {
        # The flags rather than the environment variables behind them: what the
        # unit passes is then readable in `systemctl cat verkstead`, which is
        # where a human goes to find out what this service is actually running.
        ExecStart = lib.escapeShellArgs (
          [
            "${cfg.package}/bin/verkstead"
            "serve"
            "--listen"
            cfg.listen
            "--peer-listen"
            cfg.peerListen
            "--data-dir"
            stateDir
            "--build-cache-dir"
            cacheDir
            "--session-memory-ceiling"
            cfg.sessionMemoryCeiling
          ]
          # `paths` is not passed to anything: it is the unit's namespace and
          # the server is never told it exists. One flag per bind rather than
          # the `:`-separated form the environment variable takes, because a
          # path with a colon in it would split in two.
          ++ lib.concatMap (bind: [
            "--sandbox-bind"
            bind
          ]) cfg.sandboxBinds
          ++ lib.optional (!cfg.updateCheck) "--no-update-check"
          ++ lib.optional (!cfg.advertising) "--no-advertising"
        );

        User = "verkstead";
        Group = "verkstead";

        # Said rather than left to systemd, which would take it from the
        # `verkstead` user's passwd entry and arrive at `/var/empty` — see the
        # `home` option for what a session reads out of it.
        Environment = [ "HOME=${cfg.home}" ];

        # systemd makes the directory and hands it over already owned; the
        # service never creates it, and it survives a restart with the database
        # in it. Relative paths the server is given resolve here too.
        #
        # The home joins it when it is under here, which is the default: a
        # directory systemd creates is one that is there on a fresh install
        # without anybody being told to make it.
        StateDirectory = [
          "verkstead"
        ]
        ++ lib.optional homeIsOurs (lib.removePrefix "/var/lib/" "${cfg.home}");
        StateDirectoryMode = "0750";

        # The shared build cache, made and owned the same way — and separately,
        # because it is the one directory here whose contents nobody would mind
        # losing: what is in it is rebuildable, and `systemctl clean --what=cache
        # verkstead` is how somebody reclaims the disk without touching the
        # database.
        CacheDirectory = "verkstead";
        CacheDirectoryMode = "0750";

        WorkingDirectory = stateDir;

        # An agent is blocked on an answer whenever the server is down, so come
        # back rather than sit in a failed state.
        Restart = "always";
        RestartSec = "5s";

        # What the server needs to be able to bound a session's memory: a cgroup
        # subtree of its own to make a child in, and the memory controller inside
        # it (ADR-0032). The server makes one child cgroup per session and writes
        # `memory.max`, `memory.swap.max` and `memory.oom.group` into it, which it
        # cannot do in a subtree systemd is still managing.
        #
        # `memory` rather than `yes`, which would delegate every controller this
        # unit could have: memory is the one the server writes, and a controller
        # delegated for nothing to do with it is reach nobody asked for.
        Delegate = "memory";

        # And the line behind the ceiling: a kernel OOM kill anywhere in this unit
        # never stops the unit. systemd's own default here is `stop`, and `stop` is
        # the whole of the second thing that went wrong in the incident ADR-0032
        # answers — one session's `bun test` was OOM-killed and systemd ended
        # `verkstead.service` over it, taking the server, every other session and
        # the Annex's reason to be up with it.
        #
        # The ceiling above is what should make such a kill one session's business.
        # This is what makes a kill the ceiling never covered survivable too: the
        # server's own process, the Compile Server, a session whose cgroup write
        # did not land.
        OOMPolicy = "continue";

        # Hardening. Three things it must not break: SQLite in WAL mode, which
        # creates `-wal` and `-shm` beside the database and so needs a
        # read-write directory rather than just a writable file; outbound
        # HTTPS — to the browser vendors' push services, whose addresses cannot
        # be enumerated ahead of time, and to GitHub for the update check, which
        # is why there is no `IPAddressAllow` here and why stopping the update
        # check is `updateCheck = false` rather than a firewall rule; and bwrap,
        # which every session runs inside and which needs namespaces, mounts and
        # a `/proc` of its own.
        #
        # Every relaxation below is one a sandbox started under this unit was
        # seen to need — the subtest in nix/vm-test.nix is that sandbox, and it
        # is what would catch one of them being quietly put back. Everything not
        # commented was tried alongside a working sandbox and left alone:
        # `PrivateUsers` and an empty `CapabilityBoundingSet` in particular look
        # like they would stop bwrap and do not, because a new user namespace
        # comes with a bounding set of its own.
        CapabilityBoundingSet = [ "" ];
        NoNewPrivileges = true;
        PrivateDevices = true;
        PrivateTmp = true;
        PrivateUsers = true;
        ProtectClock = true;
        # `private` rather than `true`, and this is the one relaxation here that
        # a sandbox did not ask for: `Delegate` above hands the server a cgroup
        # subtree and `ProtectControlGroups = true` remounts the whole of
        # `/sys/fs/cgroup` read-only over the top of it, so the delegation
        # arrives and is unusable: measured under this exact hardening, a unit
        # at `true` could not so much as `mkdir` in the subtree it had been
        # handed, and a session would then run with no ceiling at all.
        #
        # What would catch it being put back is the memory subtest in
        # nix/vm-test.nix, which reads the real service's own subtree and asks
        # whether the server managed to arrange it.
        #
        # What `private` gives up is nothing of the protection: the unit is put
        # in a cgroup namespace whose root *is* its own cgroup, mounted
        # read-write, and the rest of the machine's control groups are not
        # there to be seen rather than merely read-only. Which is also why the
        # server finds its delegated subtree at `/sys/fs/cgroup` itself — see
        # `crates/server/src/sandbox/ceiling.rs`, which composes the cgroup2
        # mount point with what `/proc/self/cgroup` says and so reads the same
        # either way.
        #
        # systemd 256 and later. An older one takes the word and fails the unit,
        # which is the failure to have: a unit that quietly started without it
        # is one whose sessions have no ceiling.
        ProtectControlGroups = "private";
        # `tmpfs` rather than `true`: both leave the home directories empty, and
        # only this one composes with the `BindPaths` below. systemd.exec(5) says
        # it outright — a bind mount cannot be nested under `/home` with
        # `ProtectHome=yes`, and `ProtectHome=tmpfs` is what to use instead.
        ProtectHome = "tmpfs";
        # `ProtectHostname` is gone: a sandbox gets a hostname of its own —
        # `bwrap --hostname verkstead` — and that setting makes `sethostname`
        # fail even inside a UTS namespace the process just created. What is
        # given up is a service that could rename the host, which it cannot do
        # anyway: it runs unprivileged with an empty capability bounding set,
        # and renaming the host needs CAP_SYS_ADMIN in the host's own namespace.
        #
        # `ProtectKernelLogs` and `ProtectKernelTunables` are gone for one
        # reason between them: each covers part of `/proc` — `/proc/kmsg` made
        # inaccessible, `/proc/sys` remounted read-only — and the kernel refuses
        # to mount a fresh procfs inside a user namespace when the procfs it
        # would be mounted over is only partly visible. bwrap mounts its own
        # `/proc`, which is what makes the sandbox's pid namespace mean
        # anything. What is given up is that the service can read the kernel
        # ring buffer; writing `/proc/sys` stays out of reach for the reason
        # above.
        ProtectKernelModules = true;
        ProtectProc = "invisible";
        # `ProcSubset = "pid"` is gone, and `ProtectProc` above is not: the
        # first hides everything in `/proc` that is not a process, and bwrap
        # reads `/proc/sys/kernel/overflowuid` before it can map a uid. The
        # second was tried alongside a working sandbox and stays.
        ProtectSystem = "strict";
        # AF_UNIX is the journal's socket and AF_NETLINK is what glibc's
        # resolver asks which interfaces exist over — neither is the server
        # reaching anywhere.
        RestrictAddressFamilies = [
          "AF_INET"
          "AF_INET6"
          "AF_UNIX"
          "AF_NETLINK"
        ];
        # Not `true`, which stops bwrap dead: an allow-list of exactly the
        # namespaces `bwrap --unshare-all --share-net` creates. `net` is not
        # among them and stays denied — the sandbox shares the host's network
        # rather than making one of its own, which is the design's own decision
        # and the one namespace whose absence a session would notice.
        RestrictNamespaces = [
          "cgroup"
          "ipc"
          "mnt"
          "pid"
          "user"
          "uts"
        ];
        RestrictRealtime = true;
        RestrictSUIDSGID = true;
        LockPersonality = true;
        # `MemoryDenyWriteExecute` is gone, and this one is not about bwrap: a
        # sandbox starts perfectly well under it, and then everything inside
        # inherits the seccomp filter. What a session runs is `claude`, which is
        # node, and V8 aborts the moment it cannot make a page it wrote
        # executable. A JIT is what a coding agent is made of, so this is a
        # setting the product cannot have rather than one it has not got round
        # to.
        SystemCallArchitectures = "native";
        SystemCallFilter = [
          "@system-service"
          # bwrap builds the sandbox's filesystem, and none of `mount`,
          # `umount2` or `pivot_root` is in `@system-service`.
          "@mount"
          "~@privileged"
          "~@resources"
          # The three calls out of `@privileged` a sandbox needs, named one at a
          # time rather than by letting the group back in: `capset` is bwrap
          # dropping capabilities, `pivot_root` is it swapping the root, and
          # `sethostname` is `--hostname`. Order matters — a name after a `~`
          # group puts that one call back.
          "capset"
          "pivot_root"
          "sethostname"
          # And `@chown`, which is in `@privileged` and is not a privileged
          # thing to do to a file one owns. Everything a session runs inherits
          # this filter, and until `SystemCallErrorNumber` below a denied call
          # did not fail — it **killed the process with SIGSYS**. What that
          # costs is not hypothetical: `sed -i` chowns its temporary file before
          # renaming it, and so dies on every in-place edit an agent makes;
          # `deno` and `dotnet` cannot start at all. A coding agent that cannot
          # run `sed -i` is the same kind of setting as the
          # `MemoryDenyWriteExecute` above — one the product cannot have.
          #
          # The group rather than its four calls one at a time, unlike the three
          # above: `chown`, `fchown`, `fchownat` and `lchown` are one thing
          # asked four ways, and a session reaching for the one spelling left
          # out would die for the same reason again.
          "@chown"
          # And `sched_setaffinity` out of `@resources`, which is a process
          # saying which cores its *own* threads may run on. The agent's `grep`
          # is a bundled `ugrep`, and it pins the threads of its pool that way
          # — so every recursive search a session made died, and what that
          # looked like from inside was a search that found nothing. The same
          # fault as `sed -i` above, one group over.
          #
          # Named one at a time, like the three out of `@privileged`: the rest
          # of `@resources` is a process reaching for somebody else's
          # scheduling or memory policy, and what this is, is a thread pool
          # asking for its own cores.
          "sched_setaffinity"
        ];
        # And a denied call **fails rather than kills**, which is the half of
        # the two findings above that was not about any one syscall. Nothing set
        # this, so a call the filter refused raised SIGSYS — `Bad system call
        # (core dumped)`, exit `159` — and both were found by the damage
        # instead of by an error: an in-place edit that silently did not happen,
        # and a search that silently found nothing. A filter that answers
        # `EPERM` is one the next denial is reported by rather than killed by.
        #
        # And `core dumped` is the literal truth of it: eleven of those deaths,
        # reproducing the two above, left eleven 1.3 GB cores in the worktree —
        # fourteen gigabytes of a repository, written by a tool that was asked
        # to search it.
        #
        # `EPERM` rather than `ENOSYS`, which is the other spelling systemd
        # takes: a program told the call does not exist concludes the kernel is
        # old and falls back on whatever it has, where *not allowed* is the
        # truth and is what a program checks for. What is given up is that a
        # process which ignores the error carries on in the state the filter
        # meant to forbid — and a coding agent dying mid-edit is the worse of
        # the two by a long way.
        SystemCallErrorNumber = "EPERM";
        UMask = "0077";

        # `ProtectSystem = "strict"` leaves the state directory writable and
        # nothing else, which is the whole of what the server writes: the Data
        # Directory is that directory, so there is nothing else to permit.

        # The `paths`, read-write, and nothing else of the filesystem they sit
        # in. Repositories and agent accounts alike: a session writes its own
        # logs and settings into the account it runs under, so read-only would
        # be the wrong half of the pair for either of them.
        #
        # Bind mounts rather than `ReadWritePaths`, because one of these is
        # usually somewhere under `/home` and `ProtectHome` replaces that with
        # an empty tmpfs: a path merely permitted under one is a path that is
        # not there to permit.
        #
        # Not prefixed with `-`, so a directory that has gone missing fails the
        # unit rather than leaving a namespace quietly narrower than what the
        # unit was told to expose.
        #
        # The Sandbox Configuration's binds come in the same way and for the
        # same reason: what the service cannot see it cannot hand to a session.
        #
        # This list is therefore the ceiling on what the settings page can add.
        # A bind typed there is saved into `config.yaml` and read at every use,
        # but it resolves inside this namespace like anything else — so one
        # naming a directory not here is reported on the page as unseen and does
        # nothing until it is named here as well. A Repo or an account is the
        # same story with a different word for it: what this list does not name
        # is answered *missing*, because inside the namespace it genuinely is.
        # That is the deliberate shape of it: a phone may widen what the server
        # does with what the unit already exposes, and only the unit widens the
        # exposure.
        #
        # The build cache is first, and it is here by the same rule rather than
        # because something is currently hiding it: `CacheDirectory` above
        # already exempts it from `ProtectSystem = "strict"`. This list is what
        # says which directories a *session* has to be able to reach, and a
        # cache missing from it is one a later tightening could take away
        # silently — from every Rust build in every sandbox, at once.
        BindPaths = [
          cacheDir
        ]
        ++ map (path: "${path}") cfg.paths
        ++ cfg.sandboxBinds;

        # A home the human named somewhere of their own, bound in for the reason
        # a `paths` entry is: it is usually under `/home`, which `ProtectHome`
        # replaces with an empty tmpfs, and a HOME that is not there is what a
        # tool reaching for one fails obscurely on. Read-only, because nothing is
        # read out of it any more and a service writing into somebody's own home
        # is not what naming one here asks for. Under the state directory there
        # is nothing to bind — systemd made it, and it is the service's own.
        BindReadOnlyPaths = lib.optional (!homeIsOurs) "${cfg.home}";
      };
    };
  };
}
