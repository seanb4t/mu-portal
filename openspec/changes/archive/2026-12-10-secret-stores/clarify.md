# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. The issues #400, #295, #287 and #348 hold the first shape of the change. The owner answered the questions below in the exploration of 2026-12-10, before the proposal. The engram record `6qc1baqbb5` holds the same decisions.

## Questions

### Q1: Which forms of a secret reference does the change add beside `env:`?

**Answer:** `keychain:` and `op://`. The forms `secret-service:`, `pass:` and a command form stay in #287.

### Q2: Does `mu world add` only read references that the user made, or does it also ask for a password and store it (#348)?

**Answer:** It also asks and stores. Asking is the default: a command that gives `--secret` is the way not to be asked.

### Q3: Which process writes a password to a store: the verb, on the machine of the user, or the server, through the API?

**Answer:** The server, through the API. The server can run on another machine later. Because of that, the owner added a rule: the use of `op` must have its own authentication, so that it never asks a person at a desktop that the person cannot reach. The change applies the same rule to the Keychain. That second part is Claude's reading of the answer, and the plan review can question it.

### Q4: How does `op` authenticate?

**Answer:** A 1Password service account first. The configuration leaves room for a Connect server later.

### Q5: Where does the server keep its own secrets, such as the token of the service account?

**Answer:** A server-specific command sets them in the Keychain: `mu secret`. The command names `set`, `list`, `remove` and `check` are Claude's proposal, and the owner accepted the shape.

The limit of a read is 60 seconds. Claude first proposed 10 seconds, and the owner asked why not a minute or more. Claude took 60 seconds, and the owner did not object.

The owner asked whether the change also generates a password with `op` and records the host of the world in the item. The item records the host, the port, the login name and the world in this change. Generation and a one-step flow for a new character are a later change (#401), and this change leaves room for them.
