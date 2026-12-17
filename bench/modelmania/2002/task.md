# Model Mania 2002

Official SOLIDWORKS Model Mania 2002 drawings. Fetch them with `scripts/fetch-modelmania.sh 2002`.
Dimensions are in millimetres (the template title block says inches; the notes and values are mm). No material is given.

## Phase 1
Drawing: `bench/modelmania/data/2002/phase1.jpg`

Model the part. Drawing notes:
- 3MM FILLETS OUTSIDE EDGES OF PART AND INSIDE OF POCKET AS SHOWN
- FILLETS REMOVED FOR CLARITY

## Phase 2
Drawing: `bench/modelmania/data/2002/phase2.jpg`

Drawing text: "CREATE 3 ADDITIONAL CONFIGURATIONS OF THE PART WITH THE FOLLOWING DIMENSIONAL CHANGES. NOTE: YOU WILL NEED TO ADD THESE CONFIGURATIONS TO THE SAME PART USED IN PHASE ONE. THE FIRST CONFIGURATION WILL ALREADY BE NAMED "Default""

| Configuration | Large hole diameter | Distance between centers | Top slope angle |
|---|---|---|---|
| Default | 70 | 100 | 15 |
| B | 60 | 125 | 10 |
| C | 50 | 150 | 7 |
| D | 40 | 175 | 5 |

Make each configuration by changing the parameters of the Phase 1 model.

## Report
For each phase (and each Phase 2 configuration): the volume of the solid in mm^3.
