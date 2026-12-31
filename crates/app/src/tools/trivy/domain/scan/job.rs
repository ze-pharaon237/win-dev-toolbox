//! Ce que fait le thread de l'outil : une série de scans, ou une base. Jamais les deux en même temps
//! (RG-09, RG-318).

use super::{
    Failure, Scanner,
    series::{self, Series, SeriesEnd},
};
use crate::{
    core::worker::{Cancel, Cancelled},
    tools::trivy::domain::bases::{Base, base_download::BaseDownload},
};

pub enum Job {
    Series(Series),
    Base(BaseDownload),
}

pub enum JobEnd {
    Series(SeriesEnd),
    Base(Base, Result<(), Failure>),
}

pub fn run(scanner: &Scanner, job: &Job, cancel: &Cancel) -> Result<JobEnd, Cancelled> {
    match job {
        Job::Series(series) => series::run(scanner, series, cancel).map(JobEnd::Series),
        Job::Base(wanted) => {
            let result = scanner.download_base(wanted, cancel)?;
            Ok(JobEnd::Base(wanted.base, result))
        }
    }
}
