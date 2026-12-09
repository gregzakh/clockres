'use strict';

function DbgClockRes() {
    const log = x => host.diagnostics.debugLog(`${x}\n`);

    if (!host.currentSession.Attributes.Target.IsKernelTarget) {
        log('Incorrect debugger environment.');
        return;
    }

    ['Maximum', 'Minimum', 'Current'].forEach(
        x => {
            let value = host.createPointerObject(
                host.getModuleSymbolAddress('nt', `Ke${"Current" === x ? "Time" : x}Increment`),
                'nt', 'unsigned long *'
            )[0];
            log(`${x} timer interval: ${parseFloat(value / 10000)} ms`);
        }
    );
}

/*
> .scriptload dbg_clockres.js
> !clockres
*/
function initializeScript() {
    return [
        new host.apiVersionSupport(1, 2),
        new host.functionAlias(DbgClockRes, 'clockres')
    ];
}