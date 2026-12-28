# ANZSRC 2020 subject codes

`subjects.csv` maps each term in `keywords.csv` to one subject in the Australian and New Zealand Standard Research Classification (ANZSRC) 2020, or to no subject when none is close. Its columns are the keyword, the scheme (`FoR` for Fields of Research, `SEO` for Socio-Economic Objectives) and the ANZSRC code. RAiD exports use it. The choice of subject for each keyword is ACORN's own, not part of ANZSRC.

Sources, downloaded 2026-12-27 from Research Vocabularies Australia:

- [Fields of Research](https://vocabs.ardc.edu.au/viewById/316), `anzsrc-2020-for-20210429.ttl`, SHA-256 `cc780ce963a5e9280d7c31f5c92ee200410c7b2beb7e86579e0bb760eb28bbf8`
- [Socio-Economic Objectives](https://vocabs.ardc.edu.au/viewById/317), `anzsrc-2020-seo-20210430.ttl`, SHA-256 `27c5a79b3e5e7be281027a50cf98abb584c6e8f5f4f8c529712854ba97bb3697`

ANZSRC 2020 is © Commonwealth of Australia 2020 and Crown Copyright New Zealand 2020. The downloaded files state no license, so this directory holds only codes and no ANZSRC labels or definitions. Look a code up at `https://linked.data.gov.au/def/anzsrc-for/2020/<code>` or `https://linked.data.gov.au/def/anzsrc-seo/2020/<code>`.

To refresh, download both files, check that every code in `subjects.csv` still exists with the intended label, and update this notice. Every keyword needs a row; leave the scheme and code empty when no subject fits.
