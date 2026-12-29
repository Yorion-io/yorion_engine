# Nepal Festival BS-RRULE Reference

BS-RRULE strings for Nepal's major festivals, with the dates the `festival_ground_truth` test suite asserts for BS 2079–2083.

> **Status.** Rows marked ✔ select the festival's **lunar** month (`X-BYLUNARMONTH`) and were checked against the published festival days of BS 2079–2083; a note under the table names any year that differs. The other rows still filter by **solar** month (`BYMONTH`) and take the first matching tithi inside it. When that solar month also holds the same tithi of the neighbouring lunar month, or in a year with an adhik month, the result is a lunar month away from the festival: the Kojagrat Purnima row gives 2023-09-29 for BS 2080, and the festival was kept on 2023-10-28. Treat unmarked rows as unverified.

All rules use `X-SKIPADHIK=TRUE` and `X-TAKE=FIRST` unless noted. Dates are calculated at Kathmandu sunrise, so a festival kept by the evening or night tithi (Lakshmi Puja, Maha Shivaratri, Holi, Krishnashtami, Kojagrat Purnima, Ghanta Karna) can be observed the day before the date a rule gives.

---

## Baisakh (Month 1)

| Festival | Tithi | BS-RRULE |
|---|---|---|
| Buddha Purnima | Purnima | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=PURNIMA;BYMONTH=1;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Akshaya Tritiya / Parashuram Jayanti | Shukla Tritiya | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLATRITIYA;X-PAKSHA=SHUKLA;BYMONTH=1;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |

> Note: Akshaya Tritiya has no Shukla Tritiya in Baisakh in some years (e.g. BS 2081) due to skipped tithi — the rule returns no instance that year.

---

## Jestha (Month 2)

| Festival | Tithi | BS-RRULE |
|---|---|---|
| Sithinakha / Kumar Shashthi ✔ | Shukla 6 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLASHASHTI;X-PAKSHA=SHUKLA;X-BYLUNARMONTH=2;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Nirjala Ekadashi ✔ | Shukla 11 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLAEKADASHI;X-PAKSHA=SHUKLA;X-BYLUNARMONTH=2;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Ganga Dashahara ✔ | Shukla 10 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLADASHAMI;X-PAKSHA=SHUKLA;X-BYLUNARMONTH=2;X-SKIPADHIK=FALSE;X-TAKE=FIRST` |

> Note: in a year with an adhik Jestha (BS 2083) Sithinakha and Nirjala Ekadashi move to the regular lunar Jestha that follows, which lies in solar Ashadh. Ganga Dashahara is kept in the adhik month, so its rule sets `X-SKIPADHIK=FALSE`.
>
> Note: the Nirjala Ekadashi fast does not always fall on the first sunrise Ekadashi. In BS 2081 two days were published (2024-06-17 for Smartas, 2024-06-18 for Vaishnavas) and the rule gives the first; in BS 2082 it was published on 2025-06-07, the day after the date the rule gives.

---

## Ashadh (Month 3)

| Festival | Tithi | BS-RRULE |
|---|---|---|
| Guru Purnima | Purnima | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=PURNIMA;BYMONTH=3;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Hari Shayani Ekadashi | Shukla 11 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLAEKADASHI;X-PAKSHA=SHUKLA;BYMONTH=3;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |

---

## Shrawan (Month 4)

| Festival | Tithi | BS-RRULE |
|---|---|---|
| Nag Panchami ✔ | Shukla 5 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLAPANCHAMI;X-PAKSHA=SHUKLA;X-BYLUNARMONTH=4;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Janai Purnima / Raksha Bandhan ✔ | Purnima | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=PURNIMA;X-BYLUNARMONTH=4;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Ghanta Karna / Gathamuga Chare | Krishna 14 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=KRISHNACHATURDASHI;X-PAKSHA=KRISHNA;X-BYLUNARMONTH=4;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Kushe Aunsi | Amavasya | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=AMAVASYA;BYMONTH=4;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |

> Note: the Ghanta Karna rule selects the lunar month, but the festival is kept on the evening the Krishna Chaturdashi is current. The published days are 2022-07-26, 2023-07-15, 2024-08-02, 2025-07-23 and 2026-08-11; the rule gives the following day in the first three years.

---

## Bhadra (Month 5)

| Festival | Tithi | BS-RRULE |
|---|---|---|
| Krishnashtami / Janmashtami | Krishna 8 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=KRISHNAASHTAMI;X-PAKSHA=KRISHNA;BYMONTH=5;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Gai Jatra | Shukla 1 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLAPRATIPADA;X-PAKSHA=SHUKLA;BYMONTH=5;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Teej | Shukla 3 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLATRITIYA;X-PAKSHA=SHUKLA;BYMONTH=5;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Rishi Panchami | Shukla 5 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLAPANCHAMI;X-PAKSHA=SHUKLA;BYMONTH=5;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Ganesh Chaturthi | Shukla 4 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLACHATURTHI;X-PAKSHA=SHUKLA;BYMONTH=5;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Gokarna Aunsi (Father's Day) | Amavasya | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=AMAVASYA;BYMONTH=5;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Indra Jatra | Shukla 12 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLADWADASHI;X-PAKSHA=SHUKLA;BYMONTH=5;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |

---

## Ashwin (Month 6) — Dashain

| Festival | Tithi | BS-RRULE |
|---|---|---|
| Ghatasthapana (Dashain Day 1) | Shukla 1 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLAPRATIPADA;X-PAKSHA=SHUKLA;BYMONTH=6;X-SKIPADHIK=TRUE` |
| Phulpati (Dashain Day 7) ✔ | Shukla 7 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLASAPTAMI;X-PAKSHA=SHUKLA;X-BYLUNARMONTH=6;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Maha Ashtami (Dashain Day 8) ✔ | Shukla 8 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLAASHTAMI;X-PAKSHA=SHUKLA;X-BYLUNARMONTH=6;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Maha Nawami (Dashain Day 9) ✔ | Shukla 9 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLANAVAMI;X-PAKSHA=SHUKLA;X-BYLUNARMONTH=6;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Bijaya Dashami (Dashain Day 10) ✔ | Shukla 10 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLADASHAMI;X-PAKSHA=SHUKLA;X-BYLUNARMONTH=6;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Kojagrat Purnima | Purnima | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=PURNIMA;BYMONTH=6;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |

> Note: lunar Ashwin's bright half often runs into solar Kartik (BS 2080, 2083), which is why these rules name the lunar month and not a solar one. `X-TAKE=FIRST` keeps the first day when the tithi is current at two sunrises (Maha Ashtami 2083).
>
> Note: Maha Nawami has no instance in BS 2081. The tithi began and ended between two sunrises, and the published calendar keeps it on the Maha Ashtami day.

---

## Kartik (Month 7) — Tihar

| Festival | Tithi | BS-RRULE |
|---|---|---|
| Kaag Tihar (Crow Day) | Krishna 13 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=KRISHNATRAYODASHI;X-PAKSHA=KRISHNA;BYMONTH=7;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Kukur Tihar (Dog Day) | Krishna 14 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=KRISHNACHATURDASHI;X-PAKSHA=KRISHNA;BYMONTH=7;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Lakshmi Puja (Tihar Day 3) | Amavasya | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=AMAVASYA;BYMONTH=7;X-SKIPADHIK=TRUE` |
| Mha Puja (Tihar Day 4, Nepal Sambat) | Shukla 1 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLAPRATIPADA;X-PAKSHA=SHUKLA;BYMONTH=7;X-SKIPADHIK=TRUE` |
| Bhai Tika (Tihar Day 5) | Shukla 2 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLADWITIYA;X-PAKSHA=SHUKLA;BYMONTH=7;X-SKIPADHIK=TRUE` |
| Chhath Puja | Shukla 6 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLASHASHTI;X-PAKSHA=SHUKLA;BYMONTH=7;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Haribodhini Ekadashi | Shukla 11 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLAEKADASHI;X-PAKSHA=SHUKLA;BYMONTH=7;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Kartik Purnima | Purnima | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=PURNIMA;BYMONTH=7;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |

---

## Mangsir (Month 8)

| Festival | Tithi | BS-RRULE |
|---|---|---|
| Yomari Punhi | Purnima | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=PURNIMA;BYMONTH=8;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Vivah Panchami | Shukla 5 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLAPANCHAMI;X-PAKSHA=SHUKLA;BYMONTH=8;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |

---

## Magh (Month 10)

| Festival | Tithi | BS-RRULE |
|---|---|---|
| Basant Panchami / Saraswati Puja | Shukla 5 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLAPANCHAMI;X-PAKSHA=SHUKLA;BYMONTH=10;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Magh Purnima / Swasthani Purnima | Purnima | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=PURNIMA;BYMONTH=10;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |

> Note: Maghe Sankranti (Magh 1) is a solar festival — use `X-CALENDAR=BS;FREQ=YEARLY;DTSTART=20790101;BYMONTH=10;BYMONTHDAY=1` instead.

---

## Falgun (Month 11)

| Festival | Tithi | BS-RRULE |
|---|---|---|
| Maha Shivaratri | Krishna 14 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=KRISHNACHATURDASHI;X-PAKSHA=KRISHNA;BYMONTH=11;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Holi / Fagu Purnima | Purnima | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=PURNIMA;BYMONTH=11;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |

---

## Chaitra (Month 12)

| Festival | Tithi | BS-RRULE |
|---|---|---|
| Ghode Jatra | Amavasya | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=AMAVASYA;BYMONTH=12;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Ram Navami | Shukla 9 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLANAVAMI;X-PAKSHA=SHUKLA;BYMONTH=12;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Chaite Dashami | Shukla 10 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLADASHAMI;X-PAKSHA=SHUKLA;BYMONTH=12;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Mahabir Jayanti | Shukla 13 | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=SHUKLATRAYODASHI;X-PAKSHA=SHUKLA;BYMONTH=12;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |
| Hanuman Jayanti | Purnima | `X-CALENDAR=PANCHANGA;FREQ=MONTHLY;DTSTART=20790101;X-TITHI=PURNIMA;BYMONTH=12;X-SKIPADHIK=TRUE;X-TAKE=FIRST` |

> Note: Ram Navami has no instance in BS 2083, where the published almanac skips Shukla Navami in Chaitra.

---

## Dates asserted by the test suite (BS 2079–2083)

These are the AD dates `festival_ground_truth` asserts for the rules above. Only the ✔ rows were checked against the published festival days; see the status note at the top.

| Festival | 2079 | 2080 | 2081 | 2082 | 2083 |
|---|---|---|---|---|---|
| Buddha Purnima | 2022-04-16 | 2023-05-05 | 2024-04-23 | 2025-05-12 | 2026-05-01 |
| Akshaya Tritiya | 2022-05-03 | 2023-04-23 | — | 2025-04-30 | 2026-04-20 |
| Sithinakha ✔ | 2022-06-05 | 2023-05-25 | 2024-06-12 | 2025-06-01 | 2026-06-20 |
| Nirjala Ekadashi ✔ | 2022-06-10 | 2023-05-31 | 2024-06-17 | 2025-06-06 | 2026-06-25 |
| Ganga Dashahara ✔ | 2022-06-09 | 2023-05-30 | 2024-06-16 | 2025-06-05 | 2026-05-26 |
| Guru Purnima | 2022-07-13 | 2023-07-03 | 2024-06-22 | 2025-07-10 | 2026-06-29 |
| Hari Shayani Ekadashi | 2022-07-10 | 2023-06-29 | 2024-06-17 | 2025-07-06 | 2026-06-25 |
| Nag Panchami ✔ | 2022-08-02 | 2023-08-21 | 2024-08-09 | 2025-07-29 | 2026-08-17 |
| Janai Purnima ✔ | 2022-08-12 | 2023-08-31 | 2024-08-19 | 2025-08-09 | 2026-08-28 |
| Ghanta Karna | 2022-07-27 | 2023-07-16 | 2024-08-03 | 2025-07-23 | 2026-08-11 |
| Kushe Aunsi | 2022-07-28 | 2023-07-17 | 2024-08-04 | 2025-07-24 | 2026-08-12 |
| Krishnashtami | 2022-08-19 | 2023-09-07 | 2024-08-27 | 2025-09-15 | 2026-09-04 |
| Gai Jatra | 2022-08-28 | 2023-09-16 | 2024-09-04 | 2025-08-24 | 2026-09-12 |
| Teej | 2022-08-30 | 2023-08-19 | 2024-09-06 | 2025-08-26 | 2026-09-14 |
| Rishi Panchami | 2022-09-01 | 2023-08-21 | 2024-09-08 | 2025-08-28 | 2026-08-17 |
| Ganesh Chaturthi | 2022-08-31 | 2023-08-20 | 2024-09-07 | 2025-08-27 | 2026-09-15 |
| Gokarna Aunsi | 2022-08-27 | 2023-09-14 | 2024-09-02 | 2025-08-23 | 2026-09-11 |
| Indra Jatra | 2022-09-07 | 2023-08-28 | 2024-09-15 | 2025-09-04 | 2026-08-24 |
| Ghatasthapana | 2022-09-26 | 2023-10-15 | 2024-10-03 | 2025-09-22 | 2026-10-11 |
| Phulpati ✔ | 2022-10-02 | 2023-10-21 | 2024-10-10 | 2025-09-29 | 2026-10-17 |
| Maha Ashtami ✔ | 2022-10-03 | 2023-10-22 | 2024-10-11 | 2025-09-30 | 2026-10-18 |
| Maha Nawami ✔ | 2022-10-04 | 2023-10-23 | — | 2025-10-01 | 2026-10-20 |
| Bijaya Dashami ✔ | 2022-10-05 | 2023-10-24 | 2024-10-12 | 2025-10-02 | 2026-10-21 |
| Kojagrat Purnima | 2022-10-09 | 2023-09-29 | 2024-09-18 | 2025-10-07 | 2026-09-26 |
| Kaag Tihar | 2022-10-23 | 2023-11-11 | 2024-10-30 | 2025-10-19 | 2026-11-07 |
| Kukur Tihar | 2022-10-24 | 2023-11-12 | 2024-10-31 | 2025-10-20 | 2026-11-08 |
| Lakshmi Puja | 2022-10-25 | 2023-11-13 | 2024-11-01 | 2025-10-21 | 2026-11-09 |
| Mha Puja | 2022-10-26 | 2023-11-14 | 2024-11-02 | 2025-10-22 | 2026-11-10 |
| Bhai Tika | 2022-10-27 | 2023-11-15 | 2024-11-03 | 2025-10-23 | 2026-11-11 |
| Chhath Puja | — | 2023-10-20 | 2024-11-07 | 2025-10-27 | 2026-11-15 |
| Haribodhini Ekadashi | 2022-11-04 | 2023-10-25 | 2024-11-12 | 2025-11-01 | 2026-10-22 |
| Kartik Purnima | 2022-11-08 | 2023-10-28 | 2024-10-17 | 2025-11-05 | 2026-10-26 |
| Yomari Punhi | 2022-12-08 | 2023-11-27 | 2024-12-15 | — | 2026-11-24 |
| Vivah Panchami | 2022-11-28 | 2023-11-18 | 2024-12-06 | 2025-11-25 | 2026-12-14 |
| Basant Panchami | 2023-01-26 | 2024-01-16 | 2025-02-03 | 2026-01-23 | 2027-02-11 |
| Magh Purnima | 2023-02-05 | 2024-01-25 | 2025-02-12 | 2026-02-01 | 2027-01-22 |
| Maha Shivaratri | 2023-02-19 | 2024-03-09 | 2025-02-27 | 2026-02-16 | 2027-03-07 |
| Holi | 2023-03-07 | 2024-02-24 | — | 2026-03-03 | — |
| Ghode Jatra | 2023-03-21 | 2024-04-08 | 2025-03-29 | 2026-03-19 | 2027-04-06 |
| Ram Navami | 2023-03-30 | 2024-03-18 | 2025-04-06 | 2026-03-27 | — |
| Chaite Dashami | 2023-03-31 | 2024-03-19 | 2025-04-07 | 2026-03-28 | 2027-03-17 |
| Mahabir Jayanti | 2023-04-04 | 2024-03-22 | 2025-04-10 | 2026-03-31 | 2027-03-20 |
| Hanuman Jayanti | 2023-04-06 | 2024-03-25 | 2025-03-14 | 2026-04-02 | 2027-03-22 |

`—` means the tithi was not current at any sunrise of the expected month that year.
