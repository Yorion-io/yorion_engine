# Calendar reference data

| Files | What they hold | Trust |
|---|---|---|
| `official_paksha_2082-2083.csv` | Lunar month of every page of the official Rastriya Panchangam | Official |
| `published_tithi_2079-2083.csv` | Tithi index of every day, as the published calendar printed it | Published, with 5 known errors listed in `almanac_ground_truth.rs` |
| `calendar_2079.csv` … `calendar_2083.csv` | The same with names and pakshas, errors corrected | Used by the tests and for the corrections |
| `calendar_2068.csv`, `2072`, `2076`, `2078` | Published tithis | Equal to the official method on every day |
| `calendar_2075.csv` | Published tithis | 2 days differ from the official method |
| `calendar_2067.csv`, `2069`, `2070`, `2071`, `2073`, `2074`, `2077` | Not usable | Whole weeks carry the wrong paksha or follow another calculation. No test reads them |
