## MODIFIED Requirements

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

## ADDED Requirements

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
