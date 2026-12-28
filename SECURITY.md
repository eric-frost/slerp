# Security

## Reporting a vulnerability

[Report it privately on GitHub](https://github.com/eric-frost/slerp/security/advisories/new).  Do not open a public issue for a problem that a malicious file could exploit.

Include the Slerp version, the operating system, the steps to reproduce the problem and, if possible, the file that causes it.  The report and its attachments are visible only to the maintainer until an advisory is published.

Slerp has one maintainer and no guaranteed response time.  Fixes go into a new release, with credit to the reporter unless they prefer otherwise.

## Supported versions

Only the [latest release](https://github.com/eric-frost/slerp/releases/latest) receives security fixes.

## Scope

Slerp opens files from untrusted sources, and file managers may open them automatically to make thumbnails.  The following problems are security issues.

- A file that causes memory corruption or runs code.
- A file that makes Slerp write outside the folder selected for extraction.
- A file that makes Slerp read unrelated files or connect to a network.
- A file that uses enough memory or processor time to disrupt the computer.
- A way for another user on the same computer to control the thumbnail helper.

A file that fails to open, displays incorrectly or closes the viewer without further effect is an ordinary bug.  [Open an issue](https://github.com/eric-frost/slerp/issues) for those.

## Protections

The readers check sizes and limit memory use, and the project fuzzes them with damaged files.  The HEIC, AVIF, PDF, SVG, JPEG XR and MetaHuman DNA decoders run in separate processes with time and memory limits.  These measures lower the risk of a malicious file but do not remove it.
