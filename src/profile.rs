use std::sync::{Arc, Mutex};
use std::time::Instant;

use wasmtime::{
    CallHook, Config, Engine, ExternType, InstancePre, Linker, Module, ResourceLimiter, Store, Trap,
};
use wasmtime_wasi::WasiCtxBuilder;
use wasmtime_wasi::p1::{self, WasiP1Ctx};
use wasmtime_wasi::p2::pipe::MemoryInputPipe;

use crate::CancellationToken;
use crate::output::{Output, Writer};

pub(crate) fn engine() -> wasmtime::Result<Engine> {
    let mut config = Config::new();
    config
        .epoch_interruption(true)
        .wasm_gc(false)
        .wasm_component_model(false)
        .wasm_multi_memory(false)
        .wasm_memory64(false);
    Engine::new(&config)
}

pub(crate) fn linker(engine: &Engine) -> wasmtime::Result<Linker<State>> {
    let mut linker: Linker<State> = Linker::new(engine);
    p1::add_to_linker_sync(&mut linker, |state| &mut state.wasi)?;
    Ok(linker)
}

pub(crate) fn prelink(
    linker: &Linker<State>,
    module: &Module,
) -> Result<InstancePre<State>, &'static str> {
    if !matches!(module.get_export("_start"), Some(ExternType::Func(start))
        if start.params().len() == 0 && start.results().len() == 0)
    {
        return Err("expected _start: () -> ()");
    }
    let imports = module.imports();
    if imports.len() != 0 && !matches!(module.get_export("memory"), Some(ExternType::Memory(_))) {
        return Err("WASI imports require a memory export");
    }
    if module
        .imports()
        .any(|import| import.module() != "wasi_snapshot_preview1" || import.name() == "poll_oneoff")
    {
        return Err("unsupported host import");
    }
    if module.resources_required().num_tables > 1 {
        return Err("expected at most one table");
    }
    linker
        .instantiate_pre(module)
        .map_err(|_| "unresolved or incompatible WASI import")
}

pub(crate) fn store(
    engine: &Engine,
    input: Vec<u8>,
    output: &Arc<Mutex<Output>>,
    memory_bytes: usize,
    deadline: Instant,
    cancellation: Option<&CancellationToken>,
) -> Store<State> {
    let wasi = WasiCtxBuilder::new()
        .stdin(MemoryInputPipe::new(input))
        .stdout(Writer {
            output: output.clone(),
            stderr: false,
            deadline,
            cancellation: cancellation.cloned(),
        })
        .stderr(Writer {
            output: output.clone(),
            stderr: true,
            deadline,
            cancellation: cancellation.cloned(),
        })
        .allow_tcp(false)
        .allow_udp(false)
        .allow_ip_name_lookup(false)
        .max_random_size(64 * 1024)
        .build_p1();
    let mut store = Store::new(
        engine,
        State {
            wasi,
            memory_bytes,
            denied: false,
        },
    );
    store.limiter(|state| state);
    store.set_epoch_deadline(1);
    let cancellation = cancellation.cloned();
    store.call_hook(move |_, event| {
        if matches!(event, CallHook::CallingHost | CallHook::ReturningFromHost)
            && (Instant::now() >= deadline
                || cancellation
                    .as_ref()
                    .is_some_and(CancellationToken::is_cancelled))
        {
            return Err(Trap::Interrupt.into());
        }
        Ok(())
    });
    store
}

pub(crate) struct State {
    wasi: WasiP1Ctx,
    memory_bytes: usize,
    pub denied: bool,
}

impl ResourceLimiter for State {
    fn memory_growing(
        &mut self,
        _: usize,
        desired: usize,
        _: Option<usize>,
    ) -> wasmtime::Result<bool> {
        if desired > self.memory_bytes {
            self.denied = true;
            return Err(wasmtime::Error::msg("guest linear memory limit exceeded"));
        }
        Ok(true)
    }

    fn table_growing(
        &mut self,
        _: usize,
        desired: usize,
        _: Option<usize>,
    ) -> wasmtime::Result<bool> {
        if desired > 16_384 {
            self.denied = true;
            return Err(wasmtime::Error::msg("guest table limit exceeded"));
        }
        Ok(true)
    }

    fn instances(&self) -> usize {
        1
    }

    fn memories(&self) -> usize {
        1
    }

    fn tables(&self) -> usize {
        1
    }
}
