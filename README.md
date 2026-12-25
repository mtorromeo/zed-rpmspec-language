# RPM Spec Language

RPM Spec language support for Zed.

## Language servers

### specls

[specls](https://github.com/glehmann/specls) runs by default. It checks the spec as you type, completes tags, macros and
package names, shows the values of macros, and offers quick fixes. The extension runs the `specls` of your `PATH`, or
else downloads the latest release.

Hover over `%{version}` in a spec: you should see its value.

specls reads the macros of the `rpm` of your system. To use those of another distribution, or on macOS and Windows, run
it in a container, with Podman or Docker:

```json
{
  "lsp": {
    "specls": {
      "binary": { "arguments": ["--container", "registry.fedoraproject.org/fedora:45"] }
    }
  }
}
```

### RPM Spec Language Server

To use [RPM Spec Language Server](https://github.com/dcermak/rpm-spec-language-server) instead, install it:

- Fedora: `sudo dnf install rpm-spec-language-server`
- Arch: [AUR package](https://aur.archlinux.org/packages/rpm-spec-language-server-git)

Make sure `rpm_lsp_server` is in your `PATH`, then enable it in your settings:

```json
{
  "languages": {
    "RPM Spec": { "language_servers": ["rpmspec", "!specls", "..."] }
  }
}
```

### Scriptlet languages

Bash and Python are highlighted by default. For RPMLua and other scriptlets, install their corresponding Zed extensions.

## Acknowledgment

The grammars come from the [rpmspec tree-sitter](https://gitlab.com/cryptomilk/tree-sitter-rpmspec) repository by [@cryptomilk](https://gitlab.com/cryptomilk).
`languages/rpmspec/highlights.scm` and `injections.scm` started as copies of its queries.
`languages/rpmbash/highlights.scm` is based on [tree-sitter-bash](https://github.com/tree-sitter/tree-sitter-bash)'s queries.

## Maintainers

- [@mtorromeo](https://github.com/mtorromeo) (original author)
- [@Its-J](https://github.com/Its-J) ([Terra](https://terra.fyralabs.com))

## License

This project is licensed under the [MIT License](LICENSE).
