# Security policy

## Supported versions

We fix security problems in the latest release and on the `master` branch.

## Reporting a problem

Please don't open a public issue. Email hello@tokito.dev with "Security report" in the subject, and tell us:

- which component, function or file is affected,
- the steps or code that show the problem,
- what someone could do with it,
- a fix, if you have one in mind.

We confirm receipt of your report. We tell you when a fix ships. We'll credit you in the release notes unless you ask us not to.

## Scope

TokitoUI draws UI. Its own code opens no network connections and starts no processes. The likely problems are panics, hangs or runaway memory use caused by unusual input. Examples are very long text, a crafted theme saved as JSON, and large data passed to tables, trees and charts.

To report a problem in the Tokito app or Tokito's services, use the same address. The [Tokito security page](https://tokito.dev/security/) has more.
