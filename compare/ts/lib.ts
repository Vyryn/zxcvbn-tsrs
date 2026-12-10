// The zxcvbn-ts default setup (common + English), bundled by run.sh like a web app would.
import { ZxcvbnFactory } from '../../zxcvbn/packages/libraries/main/src/index'
import * as common from '../../zxcvbn/packages/languages/common/src/index'
import * as en from '../../zxcvbn/packages/languages/en/src/index'

export const create = () =>
  new ZxcvbnFactory({
    dictionary: { ...common.dictionary, ...en.dictionary },
    graphs: common.adjacencyGraphs,
    translations: en.translations,
  })
