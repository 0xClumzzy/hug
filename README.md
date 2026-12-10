# hug ♡

> a soft place for hard questions

`hug` is a cozy little terminal companion. Ask it anything - a fun question, a
cybersecurity rabbit hole, a stubborn concept from class - and get an answer
right where you already are: your shell.

It is built on [opencode](https://opencode.ai), so it inherits your models,
agents and auth by default. No extra keys to juggle.

```
  ♡ hug
    a soft place for hard questions
    :help for commands · ctrl-d to leave

  ❯ why does my TCP handshake feel lonely?
  ...
  ♡ opencode · 1.42s
```
### Requirements 
- `opencode`
- `rust`

## Install

From a checkout - the installer builds with cargo and drops the binary in
`~/.local/bin`:

```bash
cd hug
./install.sh                  # or: ./install.sh --prefix /usr/local
```

Or go straight through cargo:

```bash
cargo install --path .        # puts `hug` in ~/.cargo/bin
```

Uninstall with `./install.sh --uninstall` (or just `rm ~/.local/bin/hug`).

Requires Rust (2024 edition) when building, and `opencode` on your `PATH`.

## Usage

```bash
# ask anything
hug "explain the difference between a process and a thread"

# cybersecurity, studying, shower thoughts...
hug "how does a buffer overflow actually work?"
hug "quiz me on subnetting"
hug "why is the sky pink at sunset?"

# cozy chat mode (no question = REPL)
hug
```

### Piping

```bash
cat exploit.py | hug "is this dangerous?"
echo "SELECT * FROM users;" | hug "is this injection-safe?"
```

If you both pipe input and pass a question, the piped text is appended to the
question, so the model sees both.

### Models & agents

Everything is passed straight through to opencode:

```bash
hug -m anthropic/claude-sonnet-4.6 "explain RSA like I'm 12"
hug -a build "review this design"
hug -c "what did we talk about last time?"
```

### Chat mode

```bash
hug
```

Inside chat mode:

| command | does |
|---|---|
| `:help` | show commands |
| `:new` | start a fresh conversation |
| `:model <id>` | switch model |
| `:agent <name>` | switch agent |
| `:clear` | clear the screen |
| `exit` (or ctrl-d) | leave |

Follow-up questions continue the conversation automatically. History is kept
in `~/.local/share/hug/history.txt`.

## Options

| option | meaning |
|---|---|
| `-m, --model <MODEL>` | model as `provider/model` |
| `-a, --agent <AGENT>` | opencode agent to use |
| `-c, --continue` | continue the most recent opencode session |
| `--auto` | auto-approve permissions not explicitly denied |
| `-r, --raw` | plain passthrough, no hug styling |
| `-q, --quiet` | answer only, no footer metadata |
| `-h, --help` | help |
| `-V, --version` | version |

Set `HUG_DEBUG=1` to see opencode's stderr output on success.

## How it works

`hug` is a thin, affectionate wrapper around:

```bash
opencode run [--model M] [--agent A] [--continue] [--auto] "<question>"
```

It streams opencode's answer to stdout, keeps metadata on stderr (so piping
stays clean). No hidden state, no extra network calls, no daemon - just a quick terminal friend.

On a terminal, answers are rendered softly as they arrive: headings, bullets,
quotes, inline `code` and **bold** get a little love, and fenced code blocks
grow a gentle frame while the code itself stays byte-for-byte copyable. When
stdout is piped, the raw markdown passes through untouched.

**Yours faithfully- 0xClumzZy**
## License

MIT
