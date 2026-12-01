use super::*;
pub(super) struct Rules<'a> {
    pub _region: &'a str,
}
impl Rules<'_> {
    pub(super) fn all_holidays(&self, year: i32) -> Result<Vec<Holiday>, Error> {
        Ok([
            self.observed_holidays(year)?,
            self.early_may_bank_holiday(year)?,
            self.variable_holidays(year)?,
            self.one_off_holidays(year)?,
        ]
        .concat())
    }
    pub(super) fn observed_holidays(&self, year: i32) -> Result<Vec<Holiday>, Error> {
        let holidays = IndexMap::from([
            ("New Year's Day".to_owned(), super::date(year, 1, 1)?),
            ("2nd January".to_owned(), super::date(year, 1, 2)?),
            ("St Andrew's Day".to_owned(), super::date(year, 11, 30)?),
            ("Christmas Day".to_owned(), super::date(year, 12, 25)?),
            ("Boxing Day".to_owned(), super::date(year, 12, 26)?),
        ]);
        let mut result = vec![];
        for (name, date) in holidays {
            let observed_day = match () {
                _ if name == "2nd January" => self.second_of_january(year)?,
                _ if name == "Christmas Day" => observed_christmas_day(date),
                _ if name == "Boxing Day" => observed_boxing_day(date),
                _ => weekend_to_next_monday(date),
            };
            if (observed_day).is_some() {
                result.push(Holiday {
                    name: format!("{} (substitute day)", name),
                    date: (observed_day).ok_or_else(|| Error::Calculation("Scotland".into()))?,
                    holiday_type: HolidayType::National,
                    region: None,
                });
            } else {
                result.push(Holiday {
                    name,
                    date,
                    holiday_type: HolidayType::National,
                    region: None,
                });
            }
        }
        Ok(result.clone())
    }
    pub(super) fn variable_holidays(&self, year: i32) -> Result<Vec<Holiday>, Error> {
        let easter = super::easter(year, false)?;
        Ok(vec![
            Holiday {
                name: "Good Friday".to_owned(),
                date: (easter) + Duration::days(i64::from(-(2))),
                holiday_type: HolidayType::National,
                region: None,
            },
            Holiday {
                name: "Spring bank holiday".to_owned(),
                date: parse_date(&(format!("last monday of may {}", year)))?,
                holiday_type: HolidayType::National,
                region: None,
            },
            Holiday {
                name: "Summer bank holiday".to_owned(),
                date: parse_date(&(format!("first monday of august {}", year)))?,
                holiday_type: HolidayType::National,
                region: None,
            },
        ])
    }
    pub(super) fn early_may_bank_holiday(&self, year: i32) -> Result<Vec<Holiday>, Error> {
        if (year) == (2020) {
            return Ok(vec![Holiday {
                name: "Early May bank holiday (VE day)".to_owned(),
                date: parse_date("2020-05-08")?,
                holiday_type: HolidayType::National,
                region: None,
            }]);
        }
        Ok(vec![Holiday {
            name: "Early May bank holiday".to_owned(),
            date: parse_date(&(format!("first monday of may {}", year)))?,
            holiday_type: HolidayType::National,
            region: None,
        }])
    }
    pub(super) fn one_off_holidays(&self, year: i32) -> Result<Vec<Holiday>, Error> {
        Ok(match () {
            _ if (year) == (2022) => {
                vec![
                    Holiday {
                        name: "Platinum Jubilee bank holiday".to_owned(),
                        date: parse_date("2022-06-03")?,
                        holiday_type: HolidayType::National,
                        region: None,
                    },
                    Holiday {
                        name: "Bank Holiday for the State Funeral of Queen Elizabeth II".to_owned(),
                        date: parse_date("2022-09-19")?,
                        holiday_type: HolidayType::National,
                        region: None,
                    },
                ]
            }
            _ if (year) == (2023) => {
                vec![Holiday {
                    name: "Bank holiday for the coronation of King Charles III".to_owned(),
                    date: parse_date("2023-05-08")?,
                    holiday_type: HolidayType::National,
                    region: None,
                }]
            }
            _ => {
                vec![]
            }
        })
    }
    pub(super) fn second_of_january(&self, year: i32) -> Result<Option<Date>, Error> {
        let new_years_day = parse_date(&(format!("{}-01-01", year)))?;
        let second_of_january = (new_years_day) + Duration::days(i64::from(1));
        Ok(match () {
            _ if ((new_years_day).format("%A").to_string()) == "Friday" => {
                Some(date_next(second_of_january, "monday".to_owned())?)
            }
            _ if ((new_years_day).format("%A").to_string()) == "Saturday"
                || ((new_years_day).format("%A").to_string()) == "Sunday" =>
            {
                Some(date_next(second_of_january, "tuesday".to_owned())?)
            }
            _ => None,
        })
    }
}
