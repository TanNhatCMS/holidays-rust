use super::*;
pub(super) struct Rules<'a> {
    pub _region: &'a str,
}
impl Rules<'_> {
    pub(super) fn all_holidays(&self, year: i32) -> Result<Vec<Holiday>, Error> {
        let mut fixed = vec![
            Holiday {
                name: "Tết Dương Lịch".to_owned(),
                date: parse_date(&(format!("{}-01-01", year)))?,
                holiday_type: HolidayType::National,
                region: None,
            },
            Holiday {
                name: "Ngày Giải Phóng Miền Nam, Thống Nhất Đất Nước".to_owned(),
                date: parse_date(&(format!("{}-04-30", year)))?,
                holiday_type: HolidayType::National,
                region: None,
            },
            Holiday {
                name: "Ngày Quốc Tế Lao Động".to_owned(),
                date: parse_date(&(format!("{}-05-01", year)))?,
                holiday_type: HolidayType::National,
                region: None,
            },
            Holiday {
                name: "Ngày Quốc Khánh".to_owned(),
                date: parse_date(&(format!("{}-09-02", year)))?,
                holiday_type: HolidayType::National,
                region: None,
            },
        ];
        // Ngày Tổ quốc tri ân - Ngày Thương binh, liệt sĩ, added to Article 112
        // of the Labour Code by the amendment law effective 1 March 2027.
        if year >= 2027 {
            fixed.push(Holiday {
                name: "Ngày Tổ quốc tri ân - Ngày Thương binh, liệt sĩ".to_owned(),
                date: parse_date(&(format!("{}-07-27", year)))?,
                holiday_type: HolidayType::National,
                region: None,
            });
        }
        // Ngày Văn hóa Việt Nam, a paid holiday from 2026 under Resolution
        // 28/2026/QH16 (effective 1 July 2026), later added to Article 112.
        if year >= 2026 {
            fixed.push(Holiday {
                name: "Ngày Văn hóa Việt Nam".to_owned(),
                date: parse_date(&(format!("{}-11-24", year)))?,
                holiday_type: HolidayType::National,
                region: None,
            });
        }
        let hung_kings_festival = self.get_hung_kings_festival(year)?;
        let lunar_new_year = self.get_lunar_new_year_holiday(year)?;
        let independence_day_extra = self.get_the_extra_day_for_independence_day(year)?;
        // The Lunar New Year block is excluded from substitute days: its
        // schedule is decided by the Prime Minister each year.
        let eligible = [
            fixed.clone(),
            hung_kings_festival.clone(),
            independence_day_extra.clone(),
        ]
        .concat();
        let holidays = [
            fixed,
            hung_kings_festival,
            lunar_new_year,
            independence_day_extra,
        ]
        .concat();
        let substitutes = Self::substitute_holidays(&eligible, &holidays);
        Ok([holidays, substitutes].concat())
    }
    /// Nghỉ bù: when a public holiday falls on a Saturday or Sunday, the next
    /// working day is a substitute day off (Labour Code 2019, Article 111(3)).
    /// The substitute skips weekends and days that are already holidays, so
    /// back-to-back weekend holidays such as 30 April and 1 May chain onto
    /// consecutive working days.
    fn substitute_holidays(eligible: &[Holiday], holidays: &[Holiday]) -> Vec<Holiday> {
        let mut occupied: Vec<_> = holidays.iter().map(|holiday| holiday.date).collect();
        let mut eligible: Vec<&Holiday> = eligible.iter().collect();
        eligible.sort_by_key(|holiday| holiday.date);
        let mut substitutes = Vec::new();
        for holiday in eligible {
            let weekday = holiday.date.weekday().num_days_from_sunday();
            if weekday != 0 && weekday != 6 {
                continue;
            }
            let mut date = holiday.date + Duration::days(1);
            while matches!(date.weekday().num_days_from_sunday(), 0 | 6) || occupied.contains(&date)
            {
                date += Duration::days(1);
            }
            occupied.push(date);
            substitutes.push(Holiday {
                name: format!("{} (nghỉ bù)", holiday.name),
                date,
                holiday_type: HolidayType::Observed,
                region: None,
            });
        }
        substitutes
    }
    pub(super) fn get_hung_kings_festival(&self, year: i32) -> Result<Vec<Holiday>, Error> {
        Ok(vec![Holiday {
            name: "Ngày Giỗ Tổ Hùng Vương".to_owned(),
            date: chinese_to_gregorian_date("03-10", year)?,
            holiday_type: HolidayType::National,
            region: None,
        }])
    }
    pub(super) fn get_lunar_new_year_holiday(&self, year: i32) -> Result<Vec<Holiday>, Error> {
        let first_of_jan_in_chinese_calendar = chinese_to_gregorian_date("01-01", year)?;
        Ok(vec![
            Holiday {
                name: "Ngày Hai Mươi Chín Tết".to_owned(),
                date: (first_of_jan_in_chinese_calendar) + Duration::days(i64::from(-(2))),
                holiday_type: HolidayType::National,
                region: None,
            },
            Holiday {
                name: "Ngày Ba Mươi Tết".to_owned(),
                date: (first_of_jan_in_chinese_calendar) + Duration::days(i64::from(-(1))),
                holiday_type: HolidayType::National,
                region: None,
            },
            Holiday {
                name: "Mùng Một Tết Âm Lịch".to_owned(),
                date: first_of_jan_in_chinese_calendar,
                holiday_type: HolidayType::National,
                region: None,
            },
            Holiday {
                name: "Mùng Hai Tết Âm Lịch".to_owned(),
                date: (first_of_jan_in_chinese_calendar) + Duration::days(i64::from(1)),
                holiday_type: HolidayType::National,
                region: None,
            },
            Holiday {
                name: "Mùng Ba Tết Âm Lịch".to_owned(),
                date: (first_of_jan_in_chinese_calendar) + Duration::days(i64::from(2)),
                holiday_type: HolidayType::National,
                region: None,
            },
            Holiday {
                name: "Mùng Bốn Tết Âm Lịch".to_owned(),
                date: (first_of_jan_in_chinese_calendar) + Duration::days(i64::from(3)),
                holiday_type: HolidayType::National,
                region: None,
            },
            Holiday {
                name: "Mùng Năm Tết Âm Lịch".to_owned(),
                date: (first_of_jan_in_chinese_calendar) + Duration::days(i64::from(4)),
                holiday_type: HolidayType::National,
                region: None,
            },
        ])
    }
    pub(super) fn get_the_extra_day_for_independence_day(
        &self,
        year: i32,
    ) -> Result<Vec<Holiday>, Error> {
        if (year) < (2021) {
            return Ok(vec![]);
        }
        let independence_day = parse_date(&(format!("{}-09-02", year)))?;
        if ((independence_day).weekday().num_days_from_sunday() as i32) == (1) {
            return Ok(vec![Holiday {
                name: "Ngày Sau Quốc Khánh".to_owned(),
                date: (independence_day) + Duration::days(i64::from(1)),
                holiday_type: HolidayType::National,
                region: None,
            }]);
        }
        if ((independence_day).weekday().num_days_from_sunday() as i32) == (2) {
            return Ok(vec![Holiday {
                name: "Ngày Trước Quốc Khánh".to_owned(),
                date: (independence_day) + Duration::days(i64::from(-(1))),
                holiday_type: HolidayType::National,
                region: None,
            }]);
        }
        if ((independence_day).weekday().num_days_from_sunday() as i32) == (3) {
            return Ok(vec![Holiday {
                name: "Ngày Trước Quốc Khánh".to_owned(),
                date: (independence_day) + Duration::days(i64::from(-(1))),
                holiday_type: HolidayType::National,
                region: None,
            }]);
        }
        if ((independence_day).weekday().num_days_from_sunday() as i32) == (4) {
            return Ok(vec![Holiday {
                name: "Ngày Sau Quốc Khánh".to_owned(),
                date: (independence_day) + Duration::days(i64::from(1)),
                holiday_type: HolidayType::National,
                region: None,
            }]);
        }
        if ((independence_day).weekday().num_days_from_sunday() as i32) == (5) {
            return Ok(vec![Holiday {
                name: "Ngày Trước Quốc Khánh".to_owned(),
                date: (independence_day) + Duration::days(i64::from(-(1))),
                holiday_type: HolidayType::National,
                region: None,
            }]);
        }
        if ((independence_day).weekday().num_days_from_sunday() as i32) == (6) {
            return Ok(vec![Holiday {
                name: "Ngày Trước Quốc Khánh".to_owned(),
                date: (independence_day) + Duration::days(i64::from(-(1))),
                holiday_type: HolidayType::National,
                region: None,
            }]);
        }
        if ((independence_day).weekday().num_days_from_sunday() as i32) == (0) {
            return Ok(vec![Holiday {
                name: "Ngày Sau Quốc Khánh".to_owned(),
                date: (independence_day) + Duration::days(i64::from(2)),
                holiday_type: HolidayType::National,
                region: None,
            }]);
        }
        Ok(vec![])
    }
}
