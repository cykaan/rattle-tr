use core::pin::Pin;

use pin_project_lite::pin_project;

#[cfg(feature = "rattle")]
pin_project! {
    /// UnfoldState used for stream and sink unfolds
    #[project = UnfoldStateProj]
    #[derive(Debug)]
    pub(crate) enum UnfoldState<T, R> {
        Value {
            value: crate::__r2r_held::Held<T>,
        },
        Future {
            #[pin]
            future: R,
        },
        Empty,
    }
}

#[cfg(not(feature = "rattle"))]
pin_project! {
    /// UnfoldState used for stream and sink unfolds
    #[project = UnfoldStateProj]
    #[project_replace = UnfoldStateProjReplace]
    #[derive(Debug)]
    pub(crate) enum UnfoldState<T, R> {
        Value {
            value: crate::__r2r_held::Held<T>,
        },
        Future {
            #[pin]
            future: R,
        },
        Empty,
    }
}

impl<T, R> UnfoldState<T, R> {
    pub(crate) fn project_future(self: Pin<&mut Self>) -> Option<Pin<&mut R>> {
        match self.project() {
            UnfoldStateProj::Future { future } => Some(future),
            _ => None,
        }
    }

    #[cfg(feature = "rattle")]
    pub(crate) fn take_value(mut self: Pin<&mut Self>) -> Option<T> {
        let value = match self.as_mut().project() {
            UnfoldStateProj::Value { value } => value.take(),
            _ => return None,
        };
        self.set(Self::Empty);
        value
    }

    #[cfg(not(feature = "rattle"))]
    pub(crate) fn take_value(self: Pin<&mut Self>) -> Option<T> {
        match &*self {
            Self::Value { .. } => match self.project_replace(Self::Empty) {
                UnfoldStateProjReplace::Value { value } => Some(value),
                _ => unreachable!(),
            },
            _ => None,
        }
    }
}
