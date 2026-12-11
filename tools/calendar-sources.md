# Calendar rule sources

These are maintainer references for the corrected calculations and the independent public-API examples in `tests/holidays.rs`. Differential fixtures are a regression tool, not a legal calendar specification.

## Chile

- The [government's 2025 calendar](https://www.gob.cl/noticias/calendario-feriados-2025-festivos-irrenunciables-legales) places Good Friday on April 18, Holy Saturday on April 19 and the indigenous holiday on June 20. The religious holidays follow Western Easter, not fixed March dates.
- The [Labour Directorate's explanation of law 19.668](https://www.dt.gob.cl/portal/1628/w3-article-60252.html) specifies Monday shifts for June 29 and October 12 from 2000: Tuesday through Thursday move backward, Friday moves forward, Saturday and Sunday stay unchanged.
- [Law 20.299](https://www.bcn.cl/leychile/navegar?idNorma=279294) establishes October 31 from 2008, moved to the preceding Friday when Tuesday and the following Friday when Wednesday.
- [Law 20.215](https://www.bcn.cl/leychile/navegar?idNorma=264651) adds September 17 when Monday and September 20 when Friday. [Law 20.983](https://www.bcn.cl/leychile/Navegar?idNorma=1098384) adds January 2 when Monday and September 17 when Friday from 2017. These are conditional days, not annual September 20 holidays.
- [Law 21.357](https://www.bcn.cl/leychile/navegar?idNorma=1161743) establishes the southern winter-solstice day from 2021 and explicitly sets June 21 for 2021 only.
- The solstice uses Meeus, *Astronomical Algorithms*, chapter 27 (mean June solstice polynomial and table 27.C periodic corrections), and [NASA's TT-UT polynomials](https://eclipse.gsfc.nasa.gov/SEcat5/deltatpoly.html). Convert the predicted instant to continental Chile's June UTC-4 date. The supported prediction range ends at 2100. Future timezone legislation and one-off declarations still require review.

## Mexico

[The January 17, 2006 reform of Article 74](https://www.diputados.gob.mx/LeyesBiblio/ref/lft/LFT_ref24_17ene06.pdf) establishes the first Monday in February and third Mondays in March and November. Its second transitory article preserves March 21 in 2006, so the March Monday rule starts in 2007. Earlier years retain the fixed dates.

[The September 30, 2024 reform](https://www.diputados.gob.mx/sedia/biblio/prog_leg/Prog_leg_LXVI/002_DOF_30sep24.pdf) changes the six-year presidential transition holiday from December 1 to October 1. Dates are civil dates, not UTC instants converted to Mexico City time.

## Malaysia

The [2023 federal gazette](https://www.kabinet.gov.my/storage/2024/11/20220725_warta_hka2023.pdf) lists Deepavali on November 12. The [2024 government schedule](https://www.kabinet.gov.my/storage/2024/11/hka_2024.pdf) lists Deepavali on October 31 and the Agong birthday on June 3. [The birthday history](https://www.officeholidays.com/holidays/malaysia/birthday-of-spb-yang-di-pertuan-agong) records the first Saturday in June through 2016, September 9 in 2017 through 2019, June 8 in 2020 and the first Monday in June thereafter. The crate's historical birthday rule starts in 2001.

## Chinese-calendar dates

Use ICU4X's maintained traditional Chinese calendar calculation rather than the removed copy of ICU 76.1's astronomical implementation. [Hong Kong's official 2027 calendar](https://www.gov.hk/en/about/abouthk/holiday/2027.htm) places Lunar New Year on February 6 and its following holidays on February 8 and 9. February 7 is Sunday. The shared calculation also affects Indonesia, Malaysia, Vietnam and Taiwan's fallback outside its official-calendar window. Local lunar-calendar announcements remain authoritative.

## Korean lunar-calendar dates

Korea uses ICU4X's `KoreanTraditional` calendar, not the Chinese calendar. The [KASI monthly converter](https://astro.kasi.re.kr/life/pageView/5?search_year=2028&search_month=01&search_dp=1&search_check=G) identifies Seollal as lunar 1/1, Buddha's Birthday as 4/8 and Chuseok as 8/15. All three dates were checked for 1997, 2001, 2012, 2023, 2024, 2027, 2028, 2030 and 2040. KASI's official [2012 announcement](https://www.kasi.re.kr/kor/publication/post/newsMaterial/2421) and [2023 announcement](https://www.kasi.re.kr/kor/publication/post/newsMaterial/29168) also confirm Buddha's Birthday on May 28, 2012 and May 27, 2023. The 2012 case exercises Korea's different leap month; 1997, 2028 and 2030 exercise different new-moon dates, and 2040 exercises Chuseok's one-day difference.

The Korean differential fingerprint was independently generated from [PHP's merged Korean calendar fix](https://github.com/spatie/holidays/commit/4248248fd5f161d4e07d613f84d59da352455759) on ICU 76.1 for 1901 through 2100. It matches the Rust output for all 200 years. Other countries still use their existing calendars. This does not add substitute holidays or the 2026 holidays from PHP PR #360.

## Greece and Orthodox Easter

[Penteli municipality's 2024 announcement](https://penteli.gov.gr/may-first-holiday/) confirms the exceptional May Day shift to May 7. Keep the existing date-only rule and regression coverage; incidental request clock times must not affect civil dates.

Orthodox Easter is calculated in the Julian calendar and then converted to Gregorian. The difference is `year / 100 - year / 400 - 2` days for the March/April dates involved, not a fixed 13 days. The [US Naval Observatory's Easter explanation](https://aa.usno.navy.mil/faq/easter) distinguishes the calendars and ecclesiastical rules. Boundary regressions cover 1900 (April 22) and 2100 (May 2); the latter requires 14 days. The shared helper affects Bulgaria, Belarus, Georgia, Greece (including `el`), Moldova, Montenegro, North Macedonia, Romania, Serbia, Ukraine and Kosovo.

## Bulgaria

[Labour Code Article 154(2)](https://www.mlsp.government.bg/uploads/37/politiki/trud/zakonodatelstvo/eng/kt-eng-0824.pdf), amended in State Gazette 105/2016 and effective in 2017, establishes substitute non-working days for fixed holidays falling on weekends. Do not apply the recurring rule retroactively to 2016. This does not reconstruct individually declared historical days off.

## Vietnam

- [Resolution 28/2026/QH16](https://xaydungchinhsach.chinhphu.vn/ngay-24-11-hang-nam-la-ngay-van-hoa-viet-nam-nguoi-lao-dong-duoc-nghi-huong-nguyen-luong-119260113152642414.htm), adopted 24 April 2026 and effective 1 July 2026, makes 24 November (Ngày Văn hóa Việt Nam) a paid holiday from 2026.
- [The Labour Code amendment law adopted 21 November 2026](https://dantri.com.vn/lao-dong-viec-lam/them-2-ngay-nghi-le-277-va-2411-ghi-vao-bo-luat-lao-dong-20261121115503550.htm), effective 1 March 2027, adds both 24 November and 27 July (Ngày Tổ quốc tri ân - Ngày Thương binh, liệt sĩ) to Article 112, so 27 July starts in 2027.
- [Labour Code 2019, Article 111(3)](https://thuvienphapluat.vn/lao-dong-tien-luong/ngay-nghi-hang-tuan-cua-nguoi-lao-dong-trung-voi-ngay-nghi-le-tet-thi-xu-ly-the-nao-51888.html) gives a substitute day off (nghỉ bù) on the next working day when a public holiday falls on the weekly rest day. The rule is applied to every holiday except the Lunar New Year block, whose schedule the Prime Minister decides each year; individually declared annual schedules are not reconstructed.

## Differential expectations

`tests/php-parity.json` remains the unmodified pinned PHP reference. `tests/calendar-corrections.json` records fingerprints only for the configurations affected by the rules above. Every other configuration must still match the reference. The regression test checks independently sourced dates and reform boundaries so accepting a new fingerprint alone cannot establish correctness.
