// Builds stretches of the city and models people, out of the way of the picture.
import init, { build, folk } from './web.js';

let ready;
onmessage = async ({ data }) => {
  if (data.module) {
    ready = init({ module_or_path: data.module });
    return;
  }
  await ready;
  const bytes = data.folk ? folk() : build(data.far, data.i);
  postMessage({ ...data, bytes }, [bytes.buffer]);
};
