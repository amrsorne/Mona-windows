import koffi from "koffi";

const user32 = koffi.load("user32.dll");
const GetAsyncKeyState = user32.func("short __stdcall GetAsyncKeyState(int vKey)");

const VK_LBUTTON = 0x01;
const VK_RBUTTON = 0x02;
const VK_MBUTTON = 0x04;

function down(vk: number): boolean {
  return (GetAsyncKeyState(vk) & 0x8000) !== 0;
}

/** Bitmask: 1 left, 2 right, 4 other (middle). Matches Mona desktop buttons mask style. */
export function pressedMouseButtons(): number {
  let mask = 0;
  if (down(VK_LBUTTON)) mask |= 1;
  if (down(VK_RBUTTON)) mask |= 2;
  if (down(VK_MBUTTON)) mask |= 4;
  return mask;
}