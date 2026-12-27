/**
 * Une file d'attente : chaque tâche commence quand la précédente est finie. Pour les réglages
 * envoyés en bloc, où deux clics rapprochés partiraient sinon ensemble, le second avec
 * l'ancienne valeur du premier. Une tâche en échec n'arrête pas les suivantes.
 */
export function inTurn() {
    let last: Promise<unknown> = Promise.resolve();
    return <T>(task: () => Promise<T>): Promise<T> => {
        const run = last.then(task, task);
        last = run;
        return run;
    };
}
