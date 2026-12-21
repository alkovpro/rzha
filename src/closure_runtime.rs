// Captures are shared slots. Each evaluation of a nested def creates a new
// function object, even when several instances share the same native code.
type ClosureCell = std::rc::Rc<std::cell::RefCell<Option<Value>>>;
struct NestedFunction {
    weak_links: WeakLinks,
    info: SourceCode,
    name: &'static str,
    qualname: &'static str,
    module: &'static str,
    doc: Option<&'static str>,
    attributes: Value,
    metadata: std::cell::RefCell<std::collections::BTreeMap<String, Value>>,
    cells: Vec<(&'static str, ClosureCell)>,
    defaults: Vec<Option<Value>>,
    code: fn(&State, &NestedFunction, CallArgs) -> Result<Value, PyError>,
}
impl PartialEq for NestedFunction {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
impl NestedFunction {
    fn new(
        name: &'static str,
        qualname: &'static str,
        module: &'static str,
        doc: Option<&'static str>,
        info: SourceCode,
        locals: &Locals,
        defaults: Vec<Option<Value>>,
        code: fn(&State, &Self, CallArgs) -> Result<Value, PyError>,
    ) -> Value {
        let cells = info
            .freevars
            .iter()
            .map(|&n| (n, locals.capture(n)))
            .collect();
        Value::Nested(std::rc::Rc::new(Self {
            weak_links: WeakLinks::default(),
            info,
            name,
            qualname,
            module,
            doc,
            attributes: Value::dictionary(Vec::new()),
            metadata: Default::default(),
            cells,
            defaults,
            code,
        }))
    }
    fn bind_cells(&self, locals: &Locals) {
        for &(name, ref cell) in &self.cells {
            locals.bind_cell(name, cell.clone());
        }
    }
    fn field(&self, key: &str, state: &State) -> Result<Value, String> {
        if let Some(v) = self.metadata.borrow().get(key) {
            return Ok(v.clone());
        }
        match key {
            "__code__" => Ok(Value::Code(self.info)),
            "__globals__" => Ok(state.frame_globals(self.module)),
            "__closure__" if self.cells.is_empty() => Ok(Value::None),
            "__closure__" => Ok(Value::Tuple(
                self.cells
                    .iter()
                    .map(|(_, c)| Value::Cell(c.clone()))
                    .collect(),
            )),
            "__name__" => Ok(Value::text(self.name.into())),
            "__qualname__" => Ok(Value::text(self.qualname.into())),
            "__module__" => Ok(Value::text(self.module.into())),
            "__doc__" => Ok(self.doc.map_or(Value::None, |s| Value::text(s.into()))),
            "__class__" => Ok(Value::BuiltinType("function")),
            "__dict__" => Ok(self.attributes.clone()),
            _ => self
                .attributes
                .clone()
                .load_item(Value::text(key.into()), state)
                .map_err(|_| format!("AttributeError: function has no attribute {key}")),
        }
    }
}
