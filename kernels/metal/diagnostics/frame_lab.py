"""Patch only fresh laboratory copies with bounded HCQ6 and HCPR instrumentation."""
from pathlib import Path
from collect import change

HERE = Path(__file__).resolve().parent


def instrument(root):
    module = root / 'kernels/memory/mod.rs'
    source = module.read_text()
    start = source.index('    fn single(')
    end = source.index('    fn accepts(',start)
    single = source[start:end].replace('let kind = self.word(0);',
                                        'let access = Access(self.root.cast_mut(), self.owner);\n        let kind = access.read(0);')
    single = '    #[inline(always)]\n' + single.replace('self.word(', 'access.read(')
    single = single.replace('return false;', 'return true;')
    for name in ('Publication','Queue'):
        single = single.replace(name+'(self.root.cast_mut())', name+'(access)')
        change(module,'struct '+name+'(*mut u32);','struct '+name+'(Access);')
        patch_methods(module, source, name)
    change(module, source[start:end], single.replace('        true\n', '        access.control();\n        true\n'))
    with module.open('a') as stream:
        stream.write((HERE / 'frame_device.rs.in').read_text())


def patch_methods(module, source, name):
    start = source.index('impl '+name+' {')
    end = source.index('    fn run(', start)
    change(module, source[start:end], '''impl '''+name+''' {
    #[inline(always)]
    fn read(self, word: usize) -> u32 {
        self.0.read(word)
    }
    #[inline(always)]
    fn put(self, word: usize, value: u32) {
        self.0.put(word, value);
    }
    #[inline(always)]
''')

SOURCE = "6e1545b535ec7a832c9bc50c7360f2abbfe9e6b66d633bb95da11250ed6beeb1"
IR = "998935ff01f8481b9214659f84700d0f443a5c5ae62b553c5cc9361d63c6b2d7"
AIR = "250f54d595d97805e7c125770c3bb12d0115a5bf3c9c13dc62df6583854860bb"
LIB = "29bf40b0b47a9a6b56328e6447bb8e2a5692b81a8fffb22e1632ce372d6299f0"


def bind_publication(runtime):
    worker = runtime / 'publication.rs'
    change(worker, 'mod trace;', 'mod trace;\nuse super::frame_access as frames;')
    change(worker, 'device.buffer(initial.as_flattened())?',
           'device.buffer(&frames::initial(initial.as_flattened()))?')
    change(worker, 'prepare(unsafe { self.buffer.contents()? }, oracle::COMMANDS[i])?;',
           '''let bytes = unsafe { self.buffer.contents()? };
        frames::arm(bytes, 64, i + 1 == oracle::STEPS)?;
        prepare(frames::payload(bytes, 64)?, oracle::COMMANDS[i])?;''')
    change(worker, 'out.copy_from_slice(unsafe { self.buffer.contents()? });',
           '''let bytes = unsafe { self.buffer.contents()? };
        out.copy_from_slice(frames::audit(bytes, self.width, i + 1, 0)?);''')


def bind_capacity(runtime):
    worker = runtime / 'capacity/execution.rs'
    change(worker, 'mod trace;', 'mod trace;\nuse super::super::frame_access as frames;')
    change(worker, 'self.device.buffer(initial.as_flattened())',
           'self.device.buffer(&frames::initial(initial.as_flattened()))')
    change(worker, '        {\n            // Release temporary command',
           '''        // SAFETY: pre-submit or after COUNT's confirmed completion.
        let raw = unsafe { buffer.contents()? };
        frames::arm(raw, 128, op == 2 && self.trial.items == 65)?;
        {
            // Release temporary command''')
    change(worker, 'let words = self.trial.check(op, bytes)?;',
           '''let bytes = frames::audit(bytes, self.trial.width, op as usize, self.trial.items)?;
        let words = self.trial.check(op, bytes)?;''')
    change(worker, 'let base = buffer.address()?;',
           'let base = buffer.address()?.checked_add(136 * 4).ok_or(Error::Verification)?;')
    change(worker, 'Reservations::open(buffer.address()?, at)',
           'Reservations::open(buffer.address()?.checked_add(136 * 4).ok_or(Error::Verification)?, at)')
    change(worker, 'bytes[8..12].copy_from_slice(&2u32.to_le_bytes());',
           'frames::payload(bytes, 128)?[8..12].copy_from_slice(&2u32.to_le_bytes());')


def channel(metal):
    worker = metal / 'worker.rs'
    change(worker, '    let mut input = vec![0; request(cmd)?];',
           '''    if !matches!(job, 5 | 6) {return Err(Error::Input);}
    let mut input = vec![0; request(cmd)?];''')
    change(worker, '        .write_all(&output)\n        .map_err(|_| Error::Dispatch)',
           '''        .write_all(&output)
        .map_err(|_| Error::Dispatch)?;
    std::io::stdout().lock().write_all(&runtime::frame_access::trailer())
        .map_err(|_| Error::Dispatch)''')
    # Read the one-byte detector verdict only after the worker's final permit.
    pressure = metal / 'supervisor/pressure.rs'
    change(pressure, '    frames: Vec<u8>,', '    frames: Vec<u8>,\n    signal: [u8;1],')
    change(pressure, '        frames,\n    };', '        frames,\n        signal: [0],\n    };')
    change(pressure, '        eof(&mut self.link.socket)\n    }',
           '''        self.link.socket.read_exact(&mut self.signal).map_err(transport)?;
        eof(&mut self.link.socket)
    }''')
    change(pressure,'    trial.publish(report)','''    trial.publish(report)?;
    runtime::frame_access::receipt(trial.signal[0])''')
    with pressure.open('a') as stream:
        stream.write('''
pub(super) fn observed(worker:&Path,width:u32)->Result<()> {
    exercise(worker,width,Case::Control)
}
''')


def select(metal):
    # Preserve the real supervisor including cumulative limits, gates and
    # all grants. Only these two fixed families may enter the padded worker.
    main = metal.parents[1] / 'bin/hc-guard/main.rs'
    change(main, '''[64, 128, 256]
                    .into_iter()
                    .try_for_each(|width| metal::check(&path, width))''', 'metal::frame_lab(&path)')
    change(metal / 'mod.rs', 'pub use supervisor::{check,', 'pub use supervisor::{frame_lab, check,')
    with (metal / 'supervisor.rs').open('a') as stream:
        stream.write('''
/// Run one closed laboratory command under the existing supervisor.
///
/// # Errors
/// Reject bad input, incomplete transport and detected invalid accesses.
pub fn frame_lab(worker:&Path)->Result<(),Error> {
    let option = |name|std::env::var(name).ok().and_then(|v|v.parse().ok()).ok_or(Error::Input);
    let width:u32=option("HC_FRAME_WIDTH")?;
    let case:u32=option("HC_FRAME_CASE")?;
    if case==0 {return pressure::observed(worker,width);}
    let trial=runtime::capacity::Trial::new(case,width)?;
    let cmd=[6,case,width];
    let bytes=launch(worker,cmd,&[],trial.size()+1)?;
    let (&signal,payload)=bytes.split_last().ok_or(Error::Verification)?;
    capacity_trace::report(trial,cmd,payload,true,std::io::stderr())?;
    runtime::frame_access::receipt(signal)
}
''')


def isolate(root):
    from collect import copy_sources
    from trace_hcvm import ORIGINAL
    copy_sources(root)
    instrument(root)
    tools = root / 'kernels/metal'
    change(tools / 'bridge.py', ORIGINAL[0], SOURCE)
    change(tools / 'build.py', ORIGINAL[1], IR)
    change(tools / 'build.py', ORIGINAL[2], LIB)
    metal = root / 'crates/driver/src/device/metal'
    runtime = metal / 'runtime'
    change(metal / 'runtime.rs', 'pub(super) mod capacity;',
           'pub(super) mod capacity;\npub(super) mod frame_access;')
    (runtime / 'frame_access.rs').write_text((HERE/'frame_access.rs').read_text()
                                             + (HERE/'frame_runtime.rs.in').read_text())
    (runtime / 'frame_order.rs').write_bytes((HERE/'frame_order.rs').read_bytes())
    bind_publication(runtime)
    bind_capacity(runtime)
    channel(metal)
    select(metal)
