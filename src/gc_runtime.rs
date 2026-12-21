// Trial deletion over ordinary instances and lists reachable through their attributes.
// Strong references from other native representations count as external roots.
// A shared list contributes its outgoing edges once, however many owners it has.
// Tuples and records store their elements by value in this runtime.
type CollectedList = std::rc::Rc<std::cell::RefCell<Vec<Value>>>;
struct CollectionGraph {
    instances: std::collections::HashMap<*const InstanceData, usize>,
    lists: std::collections::HashMap<*const std::cell::RefCell<Vec<Value>>, usize>,
    pending: Vec<(usize, CollectedList)>,
    external: Vec<usize>,
    edges: Vec<Vec<usize>>,
}
impl CollectionGraph {
    fn visit(&mut self, from: usize, value: &Value) {
        let to = match value {
            Value::Instance(obj) => self.instances.get(&std::rc::Rc::as_ptr(obj)).copied(),
            Value::List(items, _) => {
                let key = std::rc::Rc::as_ptr(items);
                Some(if let Some(&id) = self.lists.get(&key) {
                    id
                } else {
                    let id = self.edges.len();
                    self.lists.insert(key, id);
                    self.edges.push(Vec::new());
                    self.external.push(std::rc::Rc::strong_count(items));
                    self.pending.push((id, items.clone()));
                    id
                })
            }
            Value::Tuple(items) | Value::Record(_, items) => {
                for item in items {
                    self.visit(from, item);
                }
                None
            }
            _ => None,
        };
        if let Some(to) = to {
            self.edges[from].push(to);
            self.external[to] -= 1;
        }
    }
}
#[derive(Default)]
struct InstanceCollector {
    disabled: bool,
    objects: Vec<(std::rc::Weak<InstanceData>, u8)>,
    allocations: usize,
    young_collections: usize,
    middle_collections: usize,
}
impl InstanceCollector {
    fn track(&mut self, object: &std::rc::Rc<InstanceData>) {
        self.objects.push((std::rc::Rc::downgrade(object), 0));
        self.allocations += 1;
        if self.allocations <= 700 {
            return;
        }
        self.allocations = 0;
        self.objects.retain(|(w, _)| w.strong_count() != 0);
        if self.disabled
            || self
                .objects
                .iter()
                .filter(|(_, age)| *age == 0)
                .take(701)
                .count()
                <= 700
        {
            return;
        }
        let generation = if self.middle_collections >= 10 {
            2
        } else if self.young_collections >= 10 {
            1
        } else {
            0
        };
        self.collect(generation);
    }
    fn collect(&mut self, generation: u8) -> usize {
        self.objects.retain(|(w, _)| w.strong_count() != 0);
        let candidates: Vec<_> = self
            .objects
            .iter()
            .filter(|(_, age)| *age <= generation)
            .filter_map(|(w, _)| w.upgrade())
            .collect();
        let mut graph = CollectionGraph {
            instances: candidates
                .iter()
                .enumerate()
                .map(|(i, obj)| (std::rc::Rc::as_ptr(obj), i))
                .collect(),
            lists: Default::default(),
            pending: Vec::new(),
            external: candidates
                .iter()
                .map(|obj| std::rc::Rc::strong_count(obj) - 1)
                .collect(),
            edges: vec![Vec::new(); candidates.len()],
        };
        for (i, obj) in candidates.iter().enumerate() {
            for value in obj
                .1
                .borrow()
                .iter()
                .map(|(_, v)| v)
                .chain(obj.4.borrow().iter().map(|(_, v)| v))
            {
                graph.visit(i, value);
            }
        }
        while let Some((i, items)) = graph.pending.pop() {
            for value in items.borrow().iter() {
                graph.visit(i, value);
            }
        }
        let mut live: Vec<_> = graph.external.iter().map(|&count| count != 0).collect();
        let mut stack: Vec<_> = (0..live.len()).filter(|&i| live[i]).collect();
        while let Some(i) = stack.pop() {
            for &j in &graph.edges[i] {
                if !live[j] {
                    live[j] = true;
                    stack.push(j);
                }
            }
        }
        let mut reclaimed = 0;
        for (obj, rooted) in candidates.iter().zip(live) {
            if !rooted {
                obj.1.borrow_mut().clear();
                obj.4.borrow_mut().clear();
                reclaimed += 1;
            }
        }
        drop(candidates);
        self.objects.retain_mut(|(w, age)| {
            if *age <= generation {
                *age = (generation + 1).min(2);
            }
            w.strong_count() != 0
        });
        self.allocations = 0;
        match generation {
            0 => self.young_collections += 1,
            1 => {
                self.young_collections = 0;
                self.middle_collections += 1;
            }
            _ => {
                self.young_collections = 0;
                self.middle_collections = 0;
            }
        }
        reclaimed
    }
}
impl State {
    fn gc_call(&self, slot: &str, args: CallArgs) -> Result<Value, PyError> {
        if slot == "@gc.collect" {
            let values = args.bind(
                &["generation"],
                1,
                0,
                vec![Some(Value::Int("2".into()))],
                false,
                false,
            )?;
            let n = values[0]
                .number()
                .ok_or("TypeError: generation must be an integer")?;
            let generation = match n {
                "0" => 0,
                "1" => 1,
                "2" => 2,
                _ => return Err("ValueError: invalid generation".into()),
            };
            return Ok(Value::Int(
                self.gc.borrow_mut().collect(generation).to_string(),
            ));
        }
        if !args.pos.is_empty() || !args.keywords.is_empty() {
            return Err("TypeError: expected no arguments".into());
        }
        let mut gc = self.gc.borrow_mut();
        match slot {
            "@gc.isenabled" => return Ok(Value::Bool(!gc.disabled)),
            "@gc.enable" => gc.disabled = false,
            "@gc.disable" => gc.disabled = true,
            _ => unreachable!(),
        }
        Ok(Value::None)
    }
}
