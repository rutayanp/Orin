#![forbid(unsafe_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job { Queued, Running, Cancelling, Succeeded, Failed, Cancelled }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event { Start, Complete, Fail, Cancel, Stopped }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidTransition;
pub fn transition(state: Job, event: Event) -> Result<Job, InvalidTransition> {
    use Event::*;
    use Job::*;
    match (state, event) {
        (Queued, Start) => Ok(Running),
        (Queued, Cancel) => Ok(Cancelled),
        (Running, Complete) => Ok(Succeeded),
        (Running | Cancelling, Fail) => Ok(Failed),
        (Running, Cancel) => Ok(Cancelling),
        (Cancelling, Stopped) => Ok(Cancelled),
        _ => Err(InvalidTransition),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terminal_states_are_immutable() {
        for state in [Job::Succeeded, Job::Failed, Job::Cancelled] {
            for event in [Event::Start, Event::Complete, Event::Fail, Event::Cancel, Event::Stopped] {
                assert_eq!(transition(state, event), Err(InvalidTransition));
            }
        }
    }
    #[test]
    fn cancellation_requires_acknowledgement() {
        assert_eq!(transition(Job::Running, Event::Cancel), Ok(Job::Cancelling));
        assert_eq!(transition(Job::Cancelling, Event::Complete), Err(InvalidTransition));
        assert_eq!(transition(Job::Cancelling, Event::Stopped), Ok(Job::Cancelled));
    }
    #[test]
    fn normal_execution() {
        assert_eq!(transition(Job::Queued, Event::Start), Ok(Job::Running));
        assert_eq!(transition(Job::Running, Event::Complete), Ok(Job::Succeeded));
    }
}
