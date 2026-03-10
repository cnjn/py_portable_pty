


from .portable_pty import (
    PtySize,
    CommandBuilder,
    ExitStatus,
    Child,
    PtyReader,
    PtyWriter,
    MasterPty,
    SlavePty,
    PtyPair,
    PtySystem,
    native_pty_system_fn,
    __doc__ as module_doc,
)

__doc__ = module_doc
__all__ = [
    "PtySize",
    "CommandBuilder",
    "ExitStatus",
    "Child",
    "PtyReader",
    "PtyWriter",
    "MasterPty",
    "SlavePty",
    "PtyPair",
    "PtySystem",
    "native_pty_system_fn",
]
