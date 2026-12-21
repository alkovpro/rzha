def singledispatch(func):
    registry = {object: func}

    def dispatch(cls):
        for base in cls.__mro__:
            if base in registry:
                return registry[base]
        return registry[object]

    def register(cls, implementation=None):
        if implementation is not None:
            return install_type(registry, cls, implementation)
        if is_dispatch_type(cls):
            def decorator(implementation):
                return install_type(registry, cls, implementation)
            return decorator
        annotations = getattr(cls, "__annotations__", {})
        for _, declared in annotations.items():
            return install_type(registry, declared, cls)
        raise TypeError("register requires a class or an annotated function")

    def wrapper(*args, **kwargs):
        if not args:
            raise TypeError(func.__name__ + " requires at least 1 positional argument")
        implementation = dispatch(args[0].__class__)
        return implementation(*args, **kwargs)

    def clear_cache():
        pass

    wrapper.register = register
    wrapper.dispatch = dispatch
    wrapper.registry = registry_view(registry)
    wrapper._clear_cache = clear_cache
    return update_wrapper(wrapper, func)
