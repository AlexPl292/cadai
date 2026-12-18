# Model Mania — answers from community sources (research 2026-12-18)

## Method

- ~480 YouTube videos scanned: all official solution videos 2000–2022 (1 frame/s) and every community video found by ~100 searches (SolidWorks, CATIA, NX, FreeCAD, Fusion, Plasticity; EN/ES/IT/RU/VI/TR/CN/KR channels), 1 frame/2 s.
- Each frame was OCR'd with macOS Vision. Mass Properties dialogs and drawing title blocks were extracted. Key frames were checked by eye.
- The method was validated against known official answers: it reproduced 2009 228.56 g, 2010 318.63 g, 2011 232.62 g, 2013 193.34 g, 2019 131.14 g, 2022 128.69 g, 2023 337.97/356.27 g, and 2024 155.58/201.62 g.
- **Official videos at 1 s sampling:** no new mass or volume in 2000–2008, 2012, 2014–2018, 2020 or 2021. The earlier gaps are real.
- Web sources (blogs, forums, GrabCAD, Reddit, Eng-Tips) gave nothing usable. GrabCAD and solidsolutions return 403. A direct GrabCAD API call was blocked by the permission check.
- CADelics "Remastered Tutorial" videos redraw each year's sheet and print the mass in the WEIGHT field (sheet 1/2 = Phase 1, sheet 2/2 = Phase 2). Accuracy check against official values:
  - 2009, 2013 P1, 2018 and 2024 match exactly.
  - 2011 P1 reads 232.51 g against the official 232.62 g (−0.05 %).
  - So it counts as one good community source, but not an exact one.
- Timestamps are approximate (±2 s). "Confirmed" means official, or two independent sources within 0.5 %.

## Summary of new values

| Year | Phase | Value | Material | Status |
|---|---|---|---|---|
| 2008 | P1 | 394.28 g (394.258188 g) | AISI 1020 | CONFIRMED (3 community) |
| 2008 | P2 | 394.665339 g / 394.66 g | AISI 1020 | CONFIRMED (2 community) |
| 2012 | P1 | 227.82 g | Plain Carbon Steel | candidate (1 source) |
| 2012 | P2 | 193.28 g | PCS | candidate (1 source) |
| 2014 | P1 | 547.38 g / 547.67 g (spread 0.05 %) | PCS | CONFIRMED (2 community) |
| 2015 | P1 | 130.21 g (vol 16482.91 mm³) | AISI 1020 | CONFIRMED (2 masses + 1 CATIA volume) |
| 2015 | P2 | 150.38 g (CATIA vol 19035.463 mm³) | AISI 1020 | candidate (see notes) |
| 2016 | P1 | 235.49 g (vol 30191.12 mm³) | PCS | CONFIRMED (2 community) |
| 2016 | P2 | 227.83 g | PCS | candidate |
| 2017 | P1 | 136.17 g | PCS | candidate (a 2nd source used another density) |
| 2017 | P2 | 164.27 g (vol 21059.78 mm³) | PCS | CONFIRMED (2 community) |
| 2018 | P1 | 231.11 g / 231.12 g (vol 29630.04 mm³) | PCS | CONFIRMED (3 community) |
| 2018 | P2 | 189.66 g / 189.67 g (vol 24315.89 mm³) | PCS | CONFIRMED (3 community) |
| 2020 | P1 | 182.89–182.93 g (vol 23447.25–23452.95 mm³) | PCS | CONFIRMED (3 SW + 1 CATIA volume) |
| 2020 | P2 | 113.64 g | PCS | candidate |
| 2021 | single | 984.58 g (vol 126228.51–.59 mm³) | PCS | CONFIRMED (5 sources; 2 dissent) |
| 2011 | P2 | 221.4 g | AISI 1020 | candidate |
| 2013 | P2 | 193.57 g | PCS | candidate |
| 2019 | P2 | 126.51 g (vol 16218.77 mm³) | PCS | CONFIRMED (2 sources; 1 dissent 124.47 g) |
| 2001 | P1 / P2 | vol 294095.006736 / 290772.921540 mm³ | none | P1 CONFIRMED (2 sources, 0.17 %); P2 candidate |
| 2002 | P1 | vol 168393.66 / 168417.26 mm³ | none | CONFIRMED (2 sources, 0.014 %) |
| 2003 | P1 / P2 | vol 138498.974963 / 153497.346770 mm³ | none | P1 CONFIRMED (3 sources); P2 candidate |
| 2004 | P1 / P2 | vol 57967.51 / 58998.518634 mm³ | none | both CONFIRMED (2 sources each) |
| 2005 | P1 / P2 | vol 39595.393 / 32553.944 mm³ | none | candidates (1 source) |
| 2006 | P1 / P2 | vol 35753.27 vs 36151.49; 35680.42 vs 35910.17 mm³ | none | DISAGREE (~1 %) |
| 2007 | P1 | vol 420836.731703 / 420915.929 mm³ | none | CONFIRMED (0.02 %) |
| 2007 | P2 | vol 449164.067434 vs 440630.568 mm³ | none | DISAGREE (1.9 %) |
| 2000 | P1 / P2 | vol 12.49 / 15.31 in³ (2-decimal precision) | none | candidates |
| 2009 | P2 | geometry unchanged; no mass | — | — |
| 2010 | P2 | nothing found | — | — |

## Per year: sources

URL form: https://www.youtube.com/watch?v=ID. "P1" = Phase 1, "P2" = Phase 2.

### 2008 (AISI 1020)

| Phase | Value | Source | Time | Notes |
|---|---|---|---|---|
| P1 | 394.28 g, vol 49909.12 mm³ | Aaron Lohnes, KN_0UPXdYEQ | 3:48 | part "Model Mania 2008 Phase 1" |
| P1 | 394.258188 g, vol 49906.099733 mm³, ρ 0.0079 g/mm³ | 3DSolidConcepts, Ljc-PoS5JBY | 16:44 | config "Phase 1" |
| P1 | 394.28 g | CADelics, eZ0fhflzl2E | 0:12 | sheet 1/2 |
| P2 | 394.665339 g, vol 49957.637855 mm³ | 3DSolidConcepts, Ljc-PoS5JBY | 16:40 | config "Phase 2", checked by eye |
| P2 | 394.66 g | CADelics, eZ0fhflzl2E | 3:38 | sheet 2/2 |

### 2012 (Plain Carbon Steel)

| Phase | Value | Source | Time |
|---|---|---|---|
| P1 | 227.82 g | CADelics, Jjk8P9MBJoQ | 0:14 (checked by eye) |
| P2 | 193.28 g | CADelics, Jjk8P9MBJoQ | 3:56 (checked by eye) |

- Nothing else among 15+ videos for 2012 (Mecha Expert, 3D Zenith, AB CAD, Hindi, Fusion, NX, CATIA, FreeCAD, Quest).

### 2014 (Plain Carbon Steel)

| Phase | Value | Source | Time | Notes |
|---|---|---|---|---|
| P1 | 547.38 g, vol 70176.65 mm³ | Alex Hall, oBpW2HZyc_U | 3:28 | part matches the 2014 drawing (checked by eye) |
| P1 | 547.67 g | CADelics, rePzMMvh0Cg | 0:12 | 0.05 % from Alex Hall |

- Unrelated: Mustafa Karaca, O0pPNyWeGME (Ansys), shows vol 62445 mm³ for "Model Mania 2014 Örneği 1". The part is unverified; ignored.

### 2015 (AISI 1020; the drawing's title block reads 2014)

| Phase | Value | Source | Time | Notes |
|---|---|---|---|---|
| P1 | 130.21 g, vol 16482.91 mm³ | Solidworks Station, pSXZRdwbicg | 11:20 | also spoken |
| P1 | 130.21 g | CADelics, M8ria1H6Uy0 | 0:12 | sheet 1/2 |
| P1 | vol 16482.859 mm³ | workbenchstuff CATIA, Mxzp899bIXM | 7:36 | titled "Modelmania 2014 contest", same part |
| P1 | 130.215 g | 3DSwym "Model Mania 2021 Student Challenge" post | — | part not stated; probably the same drawing. https://3dswym.3dexperience.3ds.com/post/3dexperience-edu-students/model-mania-2021-student-challenge_RAXHQ-MHSqeaaFQ8WukPgg |
| P2 | 150.38 g | CADelics, M8ria1H6Uy0 | 2:58 | sheet 2/2 |
| P2 | vol 19035.463 mm³ | workbenchstuff CATIA, Mxzp899bIXM | 16:40 | — |
| P2 | 145.913 g | 3DSwym student post | — | the student challenge's own Phase 2 may differ |

- P2 volume check (my calculation from the sources, not a source value): 19035.463 mm³ at 7.9 g/cm³ gives ≈150.38 g, which matches CADelics. If accepted, P2 is confirmed.

### 2016 (Plain Carbon Steel)

| Phase | Value | Source | Time |
|---|---|---|---|
| P1 | 235.49 g, vol 30191.12 mm³ | EASY CAD SOLUTIONS BY ISAIAS, -9n9LS3754k | 6:56 (checked by eye) |
| P1 | 235.49 g | CADelics, U2xymJlF_ww | 0:12 |
| P2 | 227.83 g | CADelics, U2xymJlF_ww | 3:42 |

### 2017 (Plain Carbon Steel)

| Phase | Value | Source | Time | Notes |
|---|---|---|---|---|
| P1 | 136.17 g | CADelics, gHl16lDxXI8 | 0:14 (checked by eye) | — |
| P1 | 126.57 g, vol 17457.90 mm³ | Simone Orio, 5EyYKQSakww | 6:36 | Italian variant sheet with ρ 7250 kg/m³, so the mass differs |
| P2 | 164.27 g | CADelics, gHl16lDxXI8 | 2:36 (checked by eye) | — |
| P2 | 164.27 g, vol 21059.78 mm³ | Simone Orio, MrTH8iQUA-Y | 4:38 | an earlier attempt showed 164.17 g / 21047.10 mm³ |

- P1 volume check (my calculation, not a source value): Simone's volume 17457.90 mm³ at 7.8 g/cm³ gives ≈136.17 g, which matches CADelics.

### 2018 (Plain Carbon Steel)

| Phase | Value | Source | Time |
|---|---|---|---|
| P1 | 231.11 g, vol 29630.04 mm³ | SystematicsIsrael, GmtaerRC1d0 | 12:50 |
| P1 | 231.11 g | CADelics, aJMn1AIy-vM | 0:12 |
| P1 | 231.12 g | Mahtabalam redrawn sheet, mqMxzDrYOtM | 0:02 |
| P2 | 189.66 g, vol 24315.89 mm³ | Prudent Projects, 1zB4aUZ42Gk | 6:04 (checked by eye; part "Phase 2 tutorial"; also spoken) |
| P2 | 189.67 g | CADelics, aJMn1AIy-vM | 3:28 |
| P2 | 189.67 g | Mahtabalam sheet, mqMxzDrYOtM | 0:08 |

### 2020 (Plain Carbon Steel)

| Phase | Value | Source | Time | Notes |
|---|---|---|---|---|
| P1 | 182.89 g, vol 23447.25 mm³ | Isaias, 1qROdnhXfVA | 4:58 | — |
| P1 | 182.93 g, vol 23452.95 mm³ | CADSquareLabs, H8mF-YOhsgw | 7:10 | — |
| P1 | 182.93 g | CADelics, vubDMxgy9HM | 0:12 | — |
| P1 | vol 23452.679 mm³ | workbenchstuff CATIA, YGjWvSyTeQo | 11:08 | — |
| P2 | 113.64 g | CADelics, vubDMxgy9HM | 3:32 | — |

- Outlier: Aryan Fallahi, bfnMeXRiWkg, shows vol 23795.46 mm³ (no material). It differs by 1.5 % and was not used.

### 2021 (Plain Carbon Steel; the official task asks only for the factor of safety)

Value: 984.58 g. Five sources show it:

| Source | Time | Volume |
|---|---|---|
| Thane SOLIDWORKS Usergroup, 9aNyv9C9fCw | 6:10 | 126228.55 mm³ |
| Too Tall Toby, DHQk_LwwPrY | 14:02 | 126228.59 mm³ |
| Simone Orio, 5F2GWxYRT4Q | 17:04 | 126228.51 mm³ |
| 3D Zenith, zKVv6e4bLTY | 14:30; also on its sheet at 0:00 | — |
| CADelics, tLQq4HTRvDY | 0:12 | — |

Dissent:

- Isaias, 6WnBu3Sfj0Q: 981.35 g, vol 125813.86 mm³.
- Design Katha, cGOhr-YAZ7s: vol 125813.84 mm³ (aluminium).
- These two agree with each other, so there is a second interpretation (−0.33 %).
- TriMech, C8XBAybv4g8, shows 15.41 g: a different part.

### Phase 2, 2009–2013 and 2019

| Year | Phase | Value | Source | Time | Notes |
|---|---|---|---|---|---|
| 2011 | P2 | 221.4 g | CADelics, 7kxFltSHSdg | 3:18 | — |
| 2013 | P2 | 193.57 g | CADelics, -PMfKu2cDec | 3:06 | — |
| 2019 | P2 | 126.51 g, vol 16218.77 mm³ | David Wilson, aPOG4J1uBF0 | 22:18 | — |
| 2019 | P2 | 126.5069 g, vol 16218.83 mm³ | Simone Orio, 2_e1anL8acc | 7:46 | Italian sheet lists 126,51 among quiz options |
| 2019 | P2 | 124.47 g, vol 15958.25 mm³ | Solidworks Station, L1Q6jew9blU | 11:02 | dissent |

- 2009 P2: no geometry change, so no new mass.
- 2010 P2: nothing found.

### 2000–2007: volumes (no material on the drawings)

| Year | Phase | Volume | Source | Time | Notes |
|---|---|---|---|---|---|
| 2000 | P1 | 12.49 in³ | 3DSolidConcepts, jf1awBkAR0c | 21:24 | IPS units, 2 decimals |
| 2000 | P2 | 15.31 in³ | 3DSolidConcepts, jf1awBkAR0c | ~25:36 | config "Phase 2", checked by eye |
| 2000 | ? | 15.40 in³ | FEArytales, w_fL99WuPOA | 45:22 | phase unclear |
| 2001 | P1 | 294095.006736 mm³ | 3DSolidConcepts, cNJrXWX2QHA | 17:06 | config "Phase 1", checked by eye |
| 2001 | ? | 293608.45 mm³ | ML&CAD, K_tMK0bBIcA | 21:52 | Default config; −0.17 % from P1 |
| 2001 | P2 | 290772.921540 mm³ | 3DSolidConcepts, cNJrXWX2QHA | 17:38 | config "Phase 2" |
| 2002 | P1 | 168393.66 | 3DSolidConcepts, xJjJHJFVCRw | 23:16 | Default config, which is the Phase 1 part; units set to IPS but the values are mm, so read as mm³ |
| 2002 | P1 | 168417.26 mm³ | Isaias, yVELEcRO8PI | 7:52 | — |
| 2003 | P1 | 138498.974963 mm³ | 3DSolidConcepts, fUXXF4_NBt4 | 23:38 | — |
| 2003 | P1 | 138497.84 mm³ | CADelics, 7F2A4d4YAiI | 6:14 | — |
| 2003 | P1 | "Mass: 138.5g" | Aaron Lohnes, hw_RW6y8PHg | 5:22 | — |
| 2003 | P2 | 153497.346770 mm³ | 3DSolidConcepts, fUXXF4_NBt4 | ~23:56 | — |
| 2003 | P2 | "152.79" | Aaron Lohnes, hw_RW6y8PHg | 10:22 | density unknown; −0.46 % |
| 2004 | P1 | 57967.51 mm³ | 3DSolidConcepts, Ah5p0Bxog1E | 28:08 | — |
| 2004 | P1 | 57965.63 mm³ | PhosphOr75 (Plasticity), p6lotzvFxf0 | 2:22 | — |
| 2004 | P2 | 58998.518634 mm³ | 3DSolidConcepts, Ah5p0Bxog1E | 28:18 | — |
| 2004 | P2 | 59035.15 mm³ | PhosphOr75, p6lotzvFxf0 | 4:18 | — |
| 2005 | P1 | 39595.393 mm³ | workbenchstuff CATIA, 68QazqK0Y-o | 8:10 | — |
| 2005 | P2 | 32553.944 mm³ | workbenchstuff CATIA, 68QazqK0Y-o | 12:44 | — |
| 2006 | P1 | 35753.273862 mm³ | 3DSolidConcepts, Jo8WpI1HZxM | 31:20 | config "Phase 1", checked by eye |
| 2006 | P1 | 36151.49 mm³ | Isaias, vtnZYQPy3_g | 7:14 | disagrees |
| 2006 | P2 | 35680.415709 mm³ | 3DSolidConcepts, Jo8WpI1HZxM | 31:28 | — |
| 2006 | P2 | 35910.17 mm³ | Isaias, vtnZYQPy3_g | 9:30 | disagrees |
| 2007 | P1 | 420836.731703 mm³ | 3DSolidConcepts, 70Dy67zk1jI | 15:36 | config "Phase 1" |
| 2007 | P1 | 420915.929 mm³ | workbenchstuff CATIA, 38mB9EvIN1A | 9:28 | — |
| 2007 | P2 | 449164.067434 mm³ | 3DSolidConcepts, 70Dy67zk1jI | 15:46 | — |
| 2007 | P2 | 440630.568 mm³ | workbenchstuff CATIA, 38mB9EvIN1A | 15:14 | disagrees |

CADelics also prints masses for these years, but the density is unknown, so they are not usable as volumes:

| Year | P1 | P2 | Video |
|---|---|---|---|
| 2001 | 2323.35 g | — | XqKnRW4uudg |
| 2005 | 311.39 g | 245.22 g | W8bitSYXBvM |
| 2006 | 285.48 g | 283.33 g | UDmutk0ZXkc |
| 2007 | 3324.51 g | 3548.4 g | mD9lR9TSZjY |

## Caveats

- All new values are community values. No official text or video states them.
- Several sources (CADelics, Mahtabalam, Simone Orio) are redrawn or localized sheets.
- Independence is not guaranteed: later solvers may copy earlier answers.
- OCR was checked by eye only for the key frames marked "checked by eye".

## Best next sources

1. Community answer package on 3DSwym (2000–2018 spreadsheet). It needs a 3DEXPERIENCE login and would settle most values.
2. CADelics drawing PDFs (QR or Telegram link t.me/cadelics). They print the WEIGHT for each sheet, including the years not scanned here (2010, 2019).
3. A second source for: 2012 (P1 and P2), 2017 P1, and P2 of 2011, 2013, 2015, 2016 and 2020. Candidates: Cammech Fusion 360 series (VI), Taoufiq ZENBI CATIA, zerootto NX. Their CAD shows volume only when the author measures it, and these scans found none.
4. 2006/2007 disagreements: re-model or find a third solver.
