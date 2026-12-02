# event-journal Specification

## Purpose
Defines the journal of events that the server keeps for all worlds, and the one event stream through which a client reads it and resumes.

## Requirements

### Requirement: One sequence for all worlds
The server SHALL give each event a sequence number. The numbers SHALL start at 1 and grow by 1 for each event, across all worlds, with no gap. Each event SHALL carry the id of its world, its kind, its source and its text.

#### Scenario: Events of two worlds share one sequence
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** a client sends `one` to `alpha/aria` and `two` to `beta/bryn`, and reads the stream from sequence 1
- **THEN** the sequence numbers of the events are 1, 2, 3 and so on, with no gap and no repeat
- **AND** each event names `alpha/aria` or `beta/bryn` as its world

### Requirement: Each event names its source
Each event SHALL have exactly one source. The sources are the game, the player, a script, the system and a credential. A line from the game SHALL have the source game. A line that a client sends SHALL have the source player. A connect or a disconnect SHALL have the source system. A login line SHALL have the source credential.

#### Scenario: Sources of a session
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client sends the line `hello` to `alpha/aria` and reads the stream
- **THEN** the event of the connect has the source system
- **AND** the event of the login line has the source credential
- **AND** the event of the sent line `hello` has the source player
- **AND** the event of the echo of `hello` from the fake world has the source game

### Requirement: The journal never holds a password
The server SHALL send the real password to the game. The server SHALL mask each event of a world before the journal records it. To mask, it SHALL replace each occurrence of the password of that world with `****`. If the result still holds the password, the whole text SHALL become `****`. No event, and no line that the server writes to stderr or to its log, SHALL contain the password.

#### Scenario: The password is replaced
- **GIVEN** the environment variable `ALPHA_PW` holds `s3cret-pw`, and the fake world `alpha/aria` reads its password from it
- **WHEN** the world connects and logs in
- **THEN** the stream holds a game event with the text `Welcome, aria.`
- **AND** the stream holds a login event with the text `connect aria ****`
- **AND** no event in the stream contains `s3cret-pw`
- **AND** the stderr of the server does not contain `s3cret-pw`

#### Scenario: A typed password is masked
- **GIVEN** the fake world `alpha/aria` reads its password `s3cret-pw` from `ALPHA_PW`
- **WHEN** a client sends `my pw is s3cret-pw` to `alpha/aria`
- **THEN** the stream holds a player event with the text `my pw is ****`
- **AND** the stream holds a game event with the text `You say, "my pw is ****"`
- **AND** no event in the stream contains `s3cret-pw`

#### Scenario: A password with a star
- **GIVEN** the password of the fake world `alpha/aria` is `a*`
- **WHEN** a client sends `aa*` to `alpha/aria`
- **THEN** the player event of the line has the text `****`
- **AND** no event in the stream contains `a*`

### Requirement: A password that cannot be masked is refused
At the start, the server SHALL refuse a password that `****` holds, and a password with CR or LF. It SHALL write an error that names the world and the variable, and exit with status 1.

#### Scenario: A password of stars is refused
- **GIVEN** the environment variable `ALPHA_PW` holds `**`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --fake-world alpha/aria=env:ALPHA_PW`
- **THEN** stderr contains `alpha/aria` and `ALPHA_PW`
- **AND** the exit status is 1

### Requirement: A stream starts from a sequence number
The `Subscribe` call SHALL take the first sequence number the client wants. The stream SHALL send every recorded event from that number in order, and then each new event as it arrives. 0 and 1 SHALL both mean the start of the journal. The first message of each stream SHALL carry the id of the server instance and the last sequence number at the time of the call. It SHALL also carry the oldest sequence number that the journal holds at that time, or 0 for an empty journal.

#### Scenario: A stream from the middle
- **GIVEN** the journal holds events 1 to 6
- **WHEN** a client subscribes from sequence 4
- **THEN** the first message carries the id of the server instance, the last sequence number 6 and the oldest sequence number 1
- **AND** the stream then sends the events 4, 5 and 6 in order
- **AND** the next event that the server records arrives on the same stream as event 7

#### Scenario: A stream from 0
- **GIVEN** the journal holds events 1 to 6
- **WHEN** a client subscribes from sequence 0
- **THEN** the stream sends the events 1 to 6 in order after the first message

#### Scenario: A stream from the next number
- **GIVEN** the journal holds events 1 to 6
- **WHEN** a client subscribes from sequence 7
- **THEN** the first message carries the last sequence number 6
- **AND** the next event on the stream is the next event that the server records, as event 7

#### Scenario: A stream from an empty journal
- **GIVEN** a journal that holds no event
- **WHEN** a client subscribes from sequence 1
- **THEN** the first message carries the last sequence number 0 and the oldest sequence number 0

#### Scenario: A stream past the end carries the oldest number
- **GIVEN** the journal holds events 1 to 6
- **WHEN** a client subscribes from sequence 8
- **THEN** the first message carries the last sequence number 6 and the oldest sequence number 1
- **AND** the stream then ends with the code `out_of_range`

### Requirement: A stream past the end ends
The first number of a `Subscribe` call can be greater than the last sequence number plus 1. Then the stream SHALL send the first message and end with the code `out_of_range`. Thus a client that resumes after a restart reads the new server instance id first.

#### Scenario: A stream past the end
- **GIVEN** the journal holds events 1 to 6
- **WHEN** a client subscribes from sequence 8
- **THEN** the first message carries the id of the server instance and the last sequence number 6
- **AND** the stream then ends with the code `out_of_range`

### Requirement: A client resumes without a gap
A client that loses its stream SHALL subscribe again from the sequence number after the last event it read. The events of both streams together SHALL hold each sequence number that the journal holds, exactly once and in order. A new server instance id SHALL tell the client that the server restarted. In that case the client SHALL drop its events and subscribe from sequence 1.

#### Scenario: Resume after a cut connection
- **GIVEN** a client reads the stream through a relay
- **WHEN** the relay cuts the connection, the server records two events, and the client resumes
- **THEN** the client reads each sequence number once, in order, with no gap

#### Scenario: Resume after a restart of the server
- **GIVEN** a client read events 1 to 5 from a server, and one of them has the text `before`
- **WHEN** the server restarts, a test sends `after` to `alpha/aria`, and the client resumes
- **THEN** the first message of the new stream carries a different server instance id
- **AND** the first event that the client holds after the reset has the sequence number 1
- **AND** the client holds no event with the text `before`

#### Scenario: Resume after the journal dropped the next number
- **GIVEN** a memory journal with a limit of 4 events, and a client that read events 1 and 2 and then lost its stream
- **WHEN** the journal records events 3 to 7, so it holds events 4 to 7, and the client subscribes again from sequence 3
- **THEN** the first message carries the oldest sequence number 4
- **AND** the client then reads the events 4, 5, 6 and 7, each once and in order

### Requirement: A slow subscriber cannot block the server
If a subscriber falls too far behind the live events, the server SHALL end its stream with the code `resource_exhausted`. The other subscribers and the worlds SHALL go on without a pause.

#### Scenario: A subscriber that does not read
- **GIVEN** a journal whose live buffer holds 4 events, one subscriber that reads nothing yet, and a second subscriber that reads
- **WHEN** the journal records 5 events, and the first subscriber then reads
- **THEN** the first read of the first subscriber gives a lag
- **AND** the stream of that subscriber ends with the code `resource_exhausted`
- **AND** the second subscriber reads every event, in order

#### Scenario: A subscriber at the edge of the buffer
- **GIVEN** a journal whose live buffer holds 4 events, and one subscriber that reads nothing yet
- **WHEN** the journal records 4 events, and the subscriber then reads
- **THEN** the subscriber reads the events 1 to 4 in order

### Requirement: Each event has a unique id
Each event SHALL carry the field `id`. The `id` SHALL be a ULID, and the server SHALL make it at the record of the event. No two events SHALL have the same id, also across a restart of the server. A stream from an earlier sequence number SHALL carry the same id for each event as the live stream. The sequence number SHALL stay the order and the point of resume.

#### Scenario: Ids in one stream
- **GIVEN** a server runs with the fake world `alpha/aria`
- **WHEN** a client sends `one`, `two` and `three` to `alpha/aria` and reads the stream
- **THEN** each event on the stream has an `id` of 26 characters
- **AND** no two events on the stream have the same `id`

#### Scenario: Ids after a restart
- **GIVEN** a client read the ids of the events of a server, and the server then restarted with the same fake world `alpha/aria`
- **WHEN** the client reads the stream from sequence 1
- **THEN** no event on the new stream has an `id` that the client read before

### Requirement: Each event carries its streams
Each event SHALL carry the field `streams`, with 1 to 8 stream names. An event that no rule sends elsewhere SHALL have the one stream `main`. The journal SHALL keep the streams, so a stream from an earlier sequence number SHALL carry the same streams as the live stream.

#### Scenario: A live event and a replay
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[Public\]'` and `stream = ["public", "main"]`
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends `[Public] hi` to `alpha/aria`, and a second client then reads the stream from sequence 1
- **THEN** both clients get the game event `You say, "[Public] hi"` with the streams `public` and `main`, and with the same `id`
- **AND** both clients get the game event `Welcome, aria.` with the one stream `main`

#### Scenario: No event without a stream
- **GIVEN** a server runs with the fake world `alpha/aria`
- **WHEN** a client sends `hi` and `@drop` to `alpha/aria`, and reads the stream
- **THEN** each event on the stream has at least one stream

### Requirement: A stream from a dropped number starts at the oldest kept event
A journal can drop its oldest events. A `Subscribe` call can ask for a number below the oldest kept number. Then the stream SHALL start at the oldest kept event. The first message SHALL carry that oldest number, so the client can tell that events are missing.

#### Scenario: A subscribe below the oldest kept event
- **GIVEN** a memory journal with a limit of 4 events that recorded events 1 to 6, so it holds events 3 to 6
- **WHEN** a client subscribes from sequence 1
- **THEN** the first message carries the last sequence number 6 and the oldest sequence number 3
- **AND** the stream then sends the events 3, 4, 5 and 6 in order

### Requirement: A stream never skips a number
After its first event, a stream SHALL send each sequence number in order with no gap. The journal can drop the next number before the stream sends it. Then the stream SHALL end with the code `resource_exhausted`, as for a subscriber that falls behind. A new `Subscribe` then starts at the oldest kept event.

#### Scenario: The journal drops the next number while a stream reads
- **GIVEN** a memory journal with a limit of 4 events holds events 1 to 4
- **AND** a subscriber from sequence 1 reads its backlog 2 events at a time, and it read event 1
- **WHEN** the journal records events 5, 6 and 7, so it holds events 4 to 7, and the subscriber reads again
- **THEN** the subscriber reads event 2, and then its stream ends with the code `resource_exhausted`
- **AND** a new subscribe from sequence 3 starts at event 4, and its first message carries the oldest sequence number 4

### Requirement: The memory journal keeps a bounded number of events
The memory journal SHALL keep at most a fixed number of events. When it is full, each new event SHALL drop the oldest event. The memory journal of `mu server` SHALL keep at most 100,000 events. The sequence numbers SHALL go on with no gap after a drop.

#### Scenario: A full journal drops its oldest event
- **GIVEN** a memory journal with a limit of 4 events
- **WHEN** it records events 1 to 6
- **THEN** the journal holds events 3 to 6, its oldest sequence number is 3 and its last sequence number is 6
- **AND** the next event that it records has the sequence number 7

#### Scenario: The limit of the server journal
- **GIVEN** the memory journal that `mu server` uses
- **WHEN** it records 100,001 events
- **THEN** its oldest sequence number is 2 and its last sequence number is 100001

### Requirement: The journal reads the events of one world
The journal SHALL read the events of one world from a sequence number, in order, at most a given count at a time. The read SHALL hold no event of another world. A read from a number below the oldest kept event SHALL start at the oldest kept event of that world. A read past the last number SHALL give no event.

#### Scenario: A read of one world
- **GIVEN** a journal that recorded `a1` for `alpha/aria`, `b1` for `beta/bryn`, `a2` for `alpha/aria` and `b2` for `beta/bryn`
- **WHEN** a caller reads the events of `alpha/aria` from sequence 1
- **THEN** the read gives `a1` with the sequence number 1 and `a2` with the sequence number 3, in that order

#### Scenario: A read of one world in pages
- **GIVEN** a journal that recorded five events for `alpha/aria`
- **WHEN** a caller reads the events of `alpha/aria` from sequence 1 with a count of 2
- **AND** the caller reads again from the number after the last event it got
- **THEN** the first read gives the sequence numbers 1 and 2, and the second read gives 3 and 4

#### Scenario: A read of one world below the oldest kept event
- **GIVEN** a memory journal with a limit of 4 events that recorded six events for `alpha/aria`, so it holds events 3 to 6
- **WHEN** a caller reads the events of `alpha/aria` from sequence 1
- **THEN** the read gives the sequence numbers 3, 4, 5 and 6

#### Scenario: A read past the last number
- **GIVEN** a journal that holds events 1 to 6
- **WHEN** a caller reads the events of `alpha/aria`, or of every world, from sequence 9
- **THEN** each read gives no event

### Requirement: A failed record waits and tries again
If the journal fails to record an event of a world, the session of that world SHALL try again with a backoff. The first wait SHALL be 100 milliseconds, and each wait SHALL double, up to 10 seconds. While it waits, the world SHALL read nothing from the game. If a try succeeds, the event SHALL keep its place before each later event of that world.

#### Scenario: The journal recovers during the wait
- **GIVEN** a connected world `alpha/aria` and a journal that fails its next 3 records
- **WHEN** the game sends the line `one` and then the line `two`
- **THEN** the journal records `one` and then `two`, with no other event of `alpha/aria` between them
- **AND** the world stays connected

#### Scenario: The journal recovers on the last try
- **GIVEN** a connected world `alpha/aria` and a journal that fails its next 8 records
- **WHEN** the game sends the line `one`
- **THEN** the journal records `one` 22.7 seconds after the first failure
- **AND** the world stays connected

#### Scenario: Other worlds go on during a wait
- **GIVEN** connected worlds `alpha/aria` and `beta/bryn`, and a journal that fails each record of `alpha/aria` only
- **WHEN** the game of `alpha/aria` sends `one`, and then the game of `beta/bryn` sends `two`
- **THEN** the journal records `two` while `alpha/aria` is still connected and still waits

### Requirement: A record that fails for 30 seconds disconnects the world
The session SHALL stop trying before the sum of its waits passes 30 seconds. If no try succeeds, the world SHALL disconnect. The server SHALL then log an error that names the world and the cause. The session SHALL try once to record the disconnect, with no wait. The world SHALL NOT connect again by itself, even with a reconnect policy. A later connect of the world SHALL record events again.

#### Scenario: The journal fails for 30 seconds
- **GIVEN** a connected world `alpha/aria` with a reconnect policy, and a journal that fails each record
- **WHEN** the game sends the line `one`, and 30 seconds pass
- **THEN** the state of `alpha/aria` is disconnected
- **AND** the log holds an error that names `alpha/aria` and the journal error
- **AND** the world does not try to connect again by itself

#### Scenario: A connect after the journal recovers
- **GIVEN** the world `alpha/aria` disconnected after 30 seconds of failed records
- **WHEN** the journal works again, and a client connects `alpha/aria`
- **THEN** the journal records the connect of `alpha/aria`

#### Scenario: A halt records the disconnect when the journal works again
- **GIVEN** a connected world `alpha/aria`, and a journal that fails its next 9 records and then works
- **WHEN** the game sends the line `one`
- **THEN** the state of `alpha/aria` is disconnected
- **AND** the journal holds a disconnect event of `alpha/aria`
- **AND** the journal holds no event with the text `one`

### Requirement: A line that went to the game is reported when its record fails
A `Send` or a `Login` writes its line to the game before the journal records it. If the record fails for good, the call SHALL fail with an error that says that the line went to the game. The API SHALL give that error the code `internal`, so a client does not send the line again.

#### Scenario: A send whose record fails
- **GIVEN** a connected world `alpha/aria`, and a journal that fails each record
- **WHEN** a client sends `hello` to `alpha/aria`
- **THEN** the game got the line `hello` exactly once
- **AND** the call fails with an error whose text says that the line went to the game
- **AND** the API gives that error the code `internal`

### Requirement: A journal failure names its cause once
The error of a failed journal call SHALL name the cause once. A subscribe that fails because the journal cannot read SHALL fail with `the journal failed: ` and the cause, with no repeat of those words.

#### Scenario: A subscribe on a journal that cannot read
- **GIVEN** a journal whose next read fails with the cause `the disk is full`
- **WHEN** a client subscribes from sequence 1
- **THEN** the error text is `the journal failed: the disk is full`

### Requirement: A journal failure ends a stream with unavailable
If the journal fails to read while a stream sends its backlog, the stream SHALL end with the code `unavailable`, and the server SHALL log the cause. The client can subscribe again.

#### Scenario: A read that fails in the middle of a backlog
- **GIVEN** a journal that holds events 1 to 4 and whose reads fail after the first page, and a stream from sequence 1 with pages of 2
- **WHEN** the stream has sent events 1 and 2
- **THEN** the stream ends with the code `unavailable`
