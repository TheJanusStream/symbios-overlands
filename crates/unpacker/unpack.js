// The page's half of the unpacker (#2126): a program on its way from the
// server goes in packed with brotli and comes out as it was built. src/lib.rs
// has why. index.html imports it, and scripts/pack_wasm.mjs, which checks every
// packed program with it before the program is put on the site.

const MORE = -1;
const END = -2;

/**
 * A stream that unpacks what goes through it.
 *
 * @param {WebAssembly.Module} unpacker  the unpacker, compiled
 * @returns {TransformStream<Uint8Array, Uint8Array>}
 */
export function unpacking(unpacker) {
    let it;
    let state = null;
    return new TransformStream({
        async start() {
            it = (await WebAssembly.instantiate(unpacker, {})).exports;
        },
        transform(arrived, controller) {
            // A program begins with a nought and brotli, packed as we pack, never
            // does. A server that unpacks by itself what it knows as packed sends
            // the program as it is.
            if (state === null && arrived.length > 0 && arrived[0] === 0) state = 'plain';
            if (state === 'plain') {
                controller.enqueue(arrived);
                return;
            }
            const most = it.room_for();
            for (let from = 0; from < arrived.length; from += most) {
                const part = arrived.subarray(from, from + most);
                // The address first: asking for it can move the memory.
                const room = it.room();
                new Uint8Array(it.memory.buffer).set(part, room);
                it.give(part.length);
                while ((state = it.unpack()) > 0) {
                    const plain = it.plain();
                    controller.enqueue(new Uint8Array(it.memory.buffer.slice(plain, plain + state)));
                }
                if (state !== MORE && state !== END) throw new Error('the packed program is broken');
            }
        },
        flush() {
            if (state !== END && state !== 'plain') throw new Error('the packed program ends too early');
        },
    });
}
