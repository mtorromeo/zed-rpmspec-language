# RPM Spec Language

RPM Spec language support for Zed.

## Prerequisites

### RPM Spec Language Server

For completion, hover, and go-to, install [RPM Spec Language Server](https://github.com/dcermak/rpm-spec-language-server).

- Fedora: `sudo dnf install rpm-spec-language-server`
- Arch: [AUR package](https://aur.archlinux.org/packages/rpm-spec-language-server-git)

Make sure `rpm_lsp_server` is installed and can be found in the PATH.

### Scriptlet languages

Install the Lua and Perl Zed extensions to get highlighting in `-p <lua>` and `-p /usr/bin/perl` scriptlets.

## Acknowledgment

The grammars come from the [rpmspec tree-sitter](https://gitlab.com/cryptomilk/tree-sitter-rpmspec) repository by [@cryptomilk](https://gitlab.com/cryptomilk).
`languages/rpmspec/highlights.scm` and `injections.scm` started as copies of its queries.
`languages/rpmbash/highlights.scm` is based on [tree-sitter-bash](https://github.com/tree-sitter/tree-sitter-bash)'s queries.

## Maintainers

- [@mtorromeo](https://github.com/mtorromeo) (original author)
- [@Its-J](https://github.com/Its-J) ([Terra](https://terra.fyralabs.com))

## License

This project is licensed under the [MIT License](LICENSE).
