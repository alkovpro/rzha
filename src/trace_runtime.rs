// Native allocation history for object() and compiled class instances. A stamp
// drops its entry with its owner. Clearing/stopping invalidates all old stamps.
#[derive(Clone, Copy, PartialEq)]
struct TraceSite {
    filename: &'static str,
    lineno: usize,
}
type TraceTable = std::cell::RefCell<std::collections::BTreeMap<u64, std::rc::Rc<Vec<TraceSite>>>>;
#[derive(Default)]
struct Recorder {
    stack: Vec<TraceSite>,
    limit: usize,
    next: u64,
    table: Option<std::rc::Rc<TraceTable>>,
}
thread_local! {static TRACER:std::cell::RefCell<Recorder>=std::cell::RefCell::new(Recorder{limit:1,..Default::default()});}
struct TraceFrameGuard;
impl TraceFrameGuard {
    fn enter(filename: &'static str) -> Self {
        TRACER.with_borrow_mut(|r| {
            r.stack.push(TraceSite {
                filename,
                lineno: 1,
            })
        });
        Self
    }
}
impl Drop for TraceFrameGuard {
    fn drop(&mut self) {
        TRACER.with_borrow_mut(|r| r.stack.pop());
    }
}
struct TraceLine {
    allocation: usize,
    execution: Option<(usize, Option<[usize; 4]>)>,
}
impl TraceLine {
    fn at(span: [usize; 4]) -> Self {
        let line = span[0];
        let allocation = if TRACE_FRAMES {
            TRACER.with_borrow_mut(|r| {
                r.stack
                    .last_mut()
                    .map_or(0, |s| std::mem::replace(&mut s.lineno, line))
            })
        } else {
            0
        };
        let execution = if EXEC_FRAMES {
            PythonFrame::swap_position(line, Some(span))
        } else {
            None
        };
        Self {
            allocation,
            execution,
        }
    }
}
impl Drop for TraceLine {
    fn drop(&mut self) {
        if let Some((line, span)) = self.execution {
            PythonFrame::swap_position(line, span);
        }
        if TRACE_FRAMES {
            TRACER.with_borrow_mut(|r| {
                if let Some(s) = r.stack.last_mut() {
                    s.lineno = self.allocation;
                }
            });
        }
    }
}
#[derive(Default)]
struct AllocationStamp {
    table: std::rc::Weak<TraceTable>,
    id: u64,
}
impl AllocationStamp {
    fn capture() -> Self {
        if !TRACE_FRAMES {
            return Self::default();
        }
        TRACER.with_borrow_mut(|r| {
            let Some(table) = &r.table else {
                return Self::default();
            };
            if r.stack.is_empty() {
                return Self::default();
            }
            let start = r.stack.len().saturating_sub(r.limit);
            r.next += 1;
            table
                .borrow_mut()
                .insert(r.next, std::rc::Rc::new(r.stack[start..].to_vec()));
            Self {
                table: std::rc::Rc::downgrade(table),
                id: r.next,
            }
        })
    }
    fn traceback(&self) -> Option<Value> {
        let table = self.table.upgrade()?;
        let v = table.borrow().get(&self.id).cloned();
        v.map(Value::Traceback)
    }
}
impl PartialEq for AllocationStamp {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
impl Drop for AllocationStamp {
    fn drop(&mut self) {
        if let Some(t) = self.table.upgrade() {
            t.borrow_mut().remove(&self.id);
        }
    }
}
fn trace_query(op: &str, args: Vec<Value>) -> Result<Value, String> {
    TRACER.with_borrow_mut(|r| match (op, args.as_slice()) {
        ("trace_active", []) => Ok(Value::Bool(r.table.is_some())),
        ("trace_limit", []) => Ok(Value::Int(r.limit.to_string())),
        ("begin_trace", [n]) => {
            let n = n
                .number()
                .ok_or("TypeError: integer frame count required")?
                .parse::<i64>()
                .map_err(|_| "OverflowError: frame count is too large")?;
            if !(1..=65535).contains(&n) {
                return Err("ValueError: the number of frames must be in range [1; 65535]".into());
            }
            if r.table.is_none() {
                r.limit = n as usize;
                r.table = Some(Default::default());
            }
            Ok(Value::None)
        }
        ("end_trace", []) => {
            r.table = None;
            Ok(Value::None)
        }
        ("clear_trace_records", []) => {
            if let Some(t) = &r.table {
                t.borrow_mut().clear();
            }
            Ok(Value::None)
        }
        ("allocation_trace", [v]) => {
            let trace = match v {
                Value::Instance(i) => i.2.traceback(),
                Value::Object(o) => o.0.traceback(),
                _ => None,
            };
            Ok(trace.unwrap_or(Value::None))
        }
        _ => Err("TypeError: invalid tracing operation or arguments".into()),
    })
}
