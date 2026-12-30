# 01 The people

## 1.1 Who is a member of the Crew

In release 1 there are two kinds. Everybody else who works for the agency is workforce: hours and no names (Sites).

| Kind | What they do | Where the player meets them |
|---|---|---|
| **Pilot** | Sits in a vehicle. The player acts through them (GDD 5.13) | In the Seat, on the loop, on the Manifest, in the Record |
| **Controller** | Holds a position on the loop | As a voice and a caption. The name stands on the Manifest and on the page of each flight |

- **A person is never drawn with a face,** and controllers are never drawn at all (GDD 9.4).
- **A position has more hands than one voice.** The named person leads a team that nobody lists. So no position is ever empty, no controller needs rest, and one of them can be heard on two flights in the same week.
- **A person on the ground doesn't fall ill** and isn't hurt in release 1. The limits for illness (CRW-M18) are filled up only in flight and in a cabin that is tested with people aboard.

## 1.2 How people join

**Controllers join by themselves.** Nobody has to be hired so that a firing can be called.

| Position | Joins | With |
|---|---|---|
| CONTROL | On the first day of the campaign. At the Stand the loop calls it TEST CONDUCTOR (PAC 4.9), and it is the same person | The campaign |
| PAD, PROPULSION, GUIDANCE, RECOVERY | On the day of the first starting Commit for a flight that has a part of theirs (PAC 10.1) | That Commit |
| CABIN | The same, with the first flight of a vehicle that has a crew cabin, also if nobody is aboard | That Commit |

**Pilots join when the player asks for them.** The Manifest has the control "Ask for pilots" from the day on which the Study of the capsule and heat shield ends (CAM 2.3). Before that there is nothing they could sit in.

- **The player says how many,** 1 to 7, and the field starts at 3. It is a Commit. Beside it stands what it costs: "3 pilots join today. Their first training takes 180 days and 8,640 hours of the trainers. It ends on 14 November 1958."
- **The same Commit books the training building** if none stands and none is being built, with its hours in the panel beside the rest (Sites 8.8). The training then waits for it, and the list says "Waits for the simulator, from {date}." (1.8). There is still only this one decision to take.
- **They join on that day,** and their basic training is booked at once (2.2).
- **Nobody is chosen.** The game shows no candidates, no figures to compare and no second offer. Who comes was fixed with the campaign (1.3), so going back and asking again brings the same people.
- **At most 14 can fly at one time** (F), because each of them needs a voice that can be told from the others (1.6), and some voices have to be left for those who have stopped. At the limit the control says: "No more can join until somebody stops flying."
- **Asking again** is possible at any time. In a campaign that goes on past the first era it is needed about once in twenty years (3.3).

**Why pilots aren't asked for earlier or later.** A crew has to be ready when the capsule is (CAM 2.14). Basic training and the first orbit's training take 240 days together. The reference campaign has a year between the first capsule that comes back from orbit and the first person who flies, and the Study of the capsule ends before both. So a player who asks when the crew cabin's Study begins is in time, and one who forgets waits eight months at most.

## 1.3 What is fixed when a person joins

A person is a number in a row: pilot 1, pilot 2, and for each position its first holder, its second and so on. Everything about them comes from the campaign's seed and from that number, never from the day or from what happened before. So the third pilot is the same person in every version of the campaign, also after a rewind and a year later (GDD 5.9, SAV-27).

| What | How it is drawn |
|---|---|
| Name | 1.4 |
| Age on 1 January of the year in which they join | A pilot 28 to 38, a controller 28 to 45, every year equally likely (F) |
| Birthday | A day of the year |
| Nine tolerances and the multiplier | CRW, section 6. Five of the nine are drawn again after each case, two for decompression and three for illness, from the seed, the person's number and the number of cases they have had, so that a rewind changes nothing (CRW-M11, M18). The other four and the multiplier never change |
| Mark (art direction 7), for pilots | A pattern of bands and a shape. The lowest free place of the 180 in an order that the seed has shuffled. A place is free if it belongs to no pilot who is still with the agency and to none who died (5.6) |
| Call sign, for pilots | 1.5 |
| Voice | 1.6 |
| Height | 1.55 to 1.90 m, for the figures of release 2 (F). Mass and use of air are the simulation's reference person and the multiplier |

- **The age is the only figure of the table that is shown** on the first day, as the year of birth. **The tolerances are never shown,** not even as a hint. The page has what was seen instead: the highest load that they stood, and whether they were ill.
- **What the first flight shows** is how much air they use, with the band of BEN 10.6, which is a third as wide from then on: "Uses 8% more air than the reference, give or take 8%." The multiplier itself is never shown, because it scales the hidden thresholds too (CRW, section 6), and a figure of it would be a hint of every tolerance.
- **The mark, the call sign and the voice are the one place** where it matters who else is there. If somebody has the one that would come, the lowest free place of the order is taken. This changes nothing that a rewind could be used for.
- **A campaign that began as a bookmark** takes a new seed for whatever is drawn later (technical design 04, section 5). The shuffles of this document keep the first seed of the campaign all the same, so that the lists, the traditions, the marks, the call signs and the voices go on where they stood. Only the tolerances of somebody who joins after that come from the new seed.

## 1.4 Names

A generator fills a name from two lists, a given name and a family name of the same **tradition**. A tradition is a set of names that people give and inherit together, such as `yoruba` or `quechua`. It is never shown. The game has no nations (GDD 9.7), so no page says where a person comes from, and nothing follows from a name.

**The traditions of release 1** are these 24. Four put the family name first, as these languages do.

| Id | Order | Id | Order | Id | Order |
|---|---|---|---|---|---|
| `akan` | given first | `georgian` | given first | `persian` | given first |
| `arabic` | given first | `german` | given first | `polish` | given first |
| `armenian` | given first | `hindi` | given first | `portuguese` | given first |
| `bengali` | given first | `igbo` | given first | `quechua` | given first |
| `chinese` | family first | `italian` | given first | `shona` | given first |
| `english` | given first | `japanese` | family first | `spanish` | given first |
| `finnish` | given first | `korean` | family first | `vietnamese` | family first |
| `french` | given first | `maori` | given first | `yoruba` | given first |

**The rule of the generator.** T = 24 is the number of traditions, and `order` is the list of them shuffled by the seed. For each tradition the seed shuffles its given names and its family names too. n is the length of the family list and m that of the given list. All counting starts at 0.

| | Pilot number k | Holder number h of position number p (order of 1.6) |
|---|---|---|
| i | k | p + 8 h |
| Tradition | `order[i mod 24]` | `order[(i + 12) mod 24]` |
| j | the whole part of i / 24 | the same |
| Family name | `family[j mod n]` | `family[n − 1 − (j mod n)]` |
| Given name | `given[(j + the whole part of j / n) mod m]` | `given[m − 1 − (the same)]` |

So 24 pilots in a row come from 24 traditions, no two people of a campaign share a family name before the lists run out, and no name depends on who else is there.

**The lists.** One file for each tradition, `packs/base/names/<id>.names.toml`, and an entry in the pack's manifest like every text (TECH 06). The game reads `order`, `given` and `family`. The rest is for whoever checks the file, and PPL-07 reads it:

```toml
order  = "given-first"               # or "family-first"
[[given]]
name   = "Adaeze"
wikidata = "Q123456"                 # the entry that has it as a given name
mostly = "women"                     # "women", "men" or "both", for the check alone
[[family]]
name   = "Okafor"
wikidata = "Q234567"
```

- **At least 40 given and 40 family names in each.** Of the given names at least 15 are mostly given to women and at least 15 mostly to men. The file says which in two lists for whoever checks it, and the game doesn't read it. No text says "he" or "she" of anybody.
- **Latin letters,** with the accents that belong to the name, all of which the game's typeface has. A name is 2 to 14 letters long, without spaces, hyphens or apostrophes.
- **A campaign keeps the lists that it began with.** A name more or less would give every tradition another order, and everybody who joined later another name. A pack that changes a list reaches the campaigns that start after it.
- **How two names are compared,** for every rule below and against `never.toml`: capitals become small letters, and a letter with an accent becomes its base letter. These are not a base letter with an accent, so they are written out: đ and ð become d, ł becomes l, ø and œ become o, ß becomes ss, æ becomes ae, ħ becomes h, ŋ becomes n, ı becomes i, þ becomes th. In a real person's name a space, a hyphen and an apostrophe are left out as well, so that "O'Hara" and "Ohara" are one name, and "Van Allen" and "VanAllen" too.
- **A family name has one form for everybody.** Where a language changes the ending for women and men, as some Slavic names do, the list has names that don't change.
- **No family name stands in two traditions,** also after its accents are taken off.
- **Where they come from.** We write the lists ourselves, and every name in them must exist as a given name or a family name in Wikidata, whose data is in the public domain ([CC0](https://www.wikidata.org/wiki/Wikidata:Licensing)). For English, the lists of [family names](https://catalog.data.gov/dataset/2010-decennial-census-of-population-and-housing-surnames) and [first names](https://catalog-old.data.gov/dataset/baby-names-from-social-security-card-applications-national-data) of the United States are CC0 too, by the entries in the government's catalog. No other source is used without a line in the manifest that names its license. A list taken whole from a book, a website or a language model without the check against Wikidata isn't used.

**Not a real astronaut.** The file `packs/base/names/never.toml` holds the names of real people. The tool in `tools/names` fills it from Wikidata: everybody who has the occupation astronaut, whether they flew or not. It has the date on which it was made, and a release makes it anew. One entry for each person:

```toml
made = 2026-12-30
[[person]]
given  = "Yuri"
family = "Gagarin"
wikidata = "Q7327"
flew_before_1975 = true              # flew in space before that year
died_in_flight_or_training = false   # died in a spacecraft or training for one
own_list = false                     # the short list of our own, rule 3
```

Building the pack fails if one of these holds, with names compared as above:

1. A given and a family name of the same tradition together are the full name of one of them, in either order. Every pair is tried, not only those that come up.
2. A family name is that of somebody who flew in space before 1975 or who died in a spacecraft or in training for one. These names say too much, whatever stands before them.
3. The family name is on a short list of our own: people whose name stands for spaceflight, although they never flew.

Whoever writes the lists then takes a name out. The game itself needs no rule for it. A name can still be that of somebody alive. Any name can, and the game says in its credits that its people are invented.

**The player can write another name** on a person's page at any time. It then stands in captions and pages, and no voice says it (TECH 06). What the Record has written before keeps the name of its day (REC 10.2). A written name isn't checked against anything.

**How a name is used.** A page of the Record, a panel and the list on the Manifest have the full name. A row of a panel, an alert and a line of the Chronicle have the full name where the sentence is about who the person is, and the call sign where it is about the flight. The loop has no name at all, only the call sign or the position.

## 1.5 Call signs

**A call sign belongs to a person, for life,** and is given when a pilot joins. The list is that of PAC 10.1, from Bishop to Zephyr, in an order that the seed has shuffled. The 21st pilot gets the first of that order with "Two" behind it, the 41st with "Three", and so on. A program that always keeps 14 people flying comes to the first "Two" after about 25 years, and to the first "Five" toward the end of the next century.

- **Until their first flight** the player can give a pilot another call sign that is free. After it, it stays.
- **A flight is called by the call sign of its commander,** the person in seat 1. That is the call sign that PAC 10.1 means. Whoever sits beside them is called by their own.
- **It is never given again,** neither after a person has stopped flying nor after they have died.
- **Controllers have none.** The position is what they are called by.

## 1.6 Voices

| No. | Position | Who holds it |
|---|---|---|
| 0 | CONTROL | A controller |
| 1 | PAD | A controller |
| 2 | PROPULSION | A controller |
| 3 | GUIDANCE | A controller |
| 4 | CABIN | A controller |
| 5 | RECOVERY | A controller |
| 6 | HOME | Someone who has flown (3.5) |

- **A controller has the voice of their position.** A successor sounds like the one before. So the player knows after three flights who is speaking (PAC 10.1), and nobody is recorded twice.
- **A pilot gets a voice of their own** when they join: the next free one of 22, in an order that the seed has shuffled. It stays with them for life, also when they speak from a Console later (GDD 9.4, audio direction 5.1). When they leave the agency it is free again. The voice of someone who died is given to nobody else in that campaign.
- **Why 22.** AUD-19 leaves room for 28 voices that can be told apart: 7 steps in pitch times 4 in pace. Six belong to the positions. If none is free, the new pilot takes the one that has been silent longest, and shares it: first that of somebody who works on the ground without a position and without a Site, the longest in that work first; if there is nobody of that kind, that of the living person who has spoken least recently of all who have one, counted from their last flight or call. Never that of somebody who died. So everybody has a voice (GDD 9.4, audio direction 5.1), the one that is shared is the one the player hears least, and a campaign in which many have died still takes new pilots.
- **No flight hangs on the ear.** The caption always says who speaks.
- **The voice isn't chosen by the name.** No voice has an accent that suggests a nation.
- **Until the voices exist** the caption carries all of it. A caption has the position or the call sign before it, and pointing at it shows the full name.

## 1.7 The page of a person

It opens from the Manifest, from any line of the Record that has the name, and from a caption. GDD 9.3 calls it the service record. It has these parts, from top to bottom, and leaves out whatever is empty:

| Part | Shows |
|---|---|
| Head | Full name, born in, joined on. For a pilot the mark and the call sign, for a controller the position |
| Now | One line: 1.8 |
| Qualified for | Each cabin with its texts, and the day on which the training or flight ended (2.1) |
| Dose | "14 of 600 mSv", with what each flight added. The added risk of CRW-M17 as a number with its band, one action deeper |
| What was seen of them | The highest load they stood, for how long and on which flight. How much air they use, against the reference (1.3). Each time they were ill or hurt |
| Flights | One row for each, the latest first: date, vehicle, seat, time from liftoff to splashdown, highest load, dose, how it ended. Each leads to the page of the flight |
| Work on the ground | Positions, trainings given, Sites in command, each with its dates |
| Life | The lines of the Chronicle about them (REC 10.2) |
| A note | The player's, as on every page of the Record |

- **What is never on it:** a score, a rank, a level, a comparison with somebody else, a number of flights to go, a word such as "best" or "veteran". Nor what isn't known: a tolerance, or how close an illness is.
- **It never goes away.** The page of a person who died has the same parts, and "Now" says it (5.6).

## 1.8 The list on the Manifest

Crew are a part of the Manifest and no place of their own (GDD 4). The list has two groups, "Can fly" and "At work on the ground", and in each the people stand by the day on which they joined. Somebody whose flying has ended and who has no post yet stands in the second group. A row has the full name, for a pilot also the mark, the call sign and what is left of the dose, and the words of the first row below that holds:

| Now | Words |
|---|---|
| Doesn't answer | "Aboard {vehicle}. Doesn't answer since 14:02." |
| Aboard | "Aboard {vehicle}." |
| Hurt or ill | "Hurt. Can fly again on 3 May 1960." "Ill. Can fly again on 3 May 1960." |
| In basic training | "In training to fly, until 29 June 1959." |
| Basic training was stopped | "Can't fly yet." |
| In training | "In training for {texts} in {cabin}, until 3 May 1960." |
| Waiting for a training | "Waits for the simulator, from 3 May 1960." |
| On a plan | "Seat 1 of {flight}, 12 June 1960." |
| Ready | "Ready." |
| Holds a position | "{POSITION}." |
| Commands a Site | "In command of {Site}." |
| Teaches | "Teaches at the training building." |
| Flying has ended, no post yet | "Flew until 60.", with the words of 3.3 for the cause |
| Left | Not in the list. The page stays in the Record |
| Died | Not in the list. The page stays in the Record |

No total stands over a group. People are never shown as a count (GDD 9.2).
