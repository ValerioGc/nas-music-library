const query = Object.assign(new EventTarget(), { matches: false });

/** Makes the window as narrow as a phone, or wide again, and tells it to the open components. */
export function setMobile(matches: boolean) {
  const changed = query.matches !== matches;
  query.matches = matches;
  window.matchMedia = () => query as MediaQueryList;
  if (changed) {
    query.dispatchEvent(new Event('change'));
  }
}
