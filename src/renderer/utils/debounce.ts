type DebouncedFunction<TArgs extends unknown[]> = ((...args: TArgs) => void) & {
    cancel: () => void;
};

const debounce = <TArgs extends unknown[]>(
    callback: (...args: TArgs) => void | Promise<void>,
    delay = 300
): DebouncedFunction<TArgs> => {
    let timeoutId: ReturnType<typeof setTimeout> | undefined;

    const debounced = ((...args: TArgs) => {
        if (timeoutId) {
            clearTimeout(timeoutId);
        }

        timeoutId = setTimeout(() => {
            timeoutId = undefined;
            void callback(...args);
        }, delay);
    }) as DebouncedFunction<TArgs>;

    debounced.cancel = () => {
        if (timeoutId) {
            clearTimeout(timeoutId);
            timeoutId = undefined;
        }
    };

    return debounced;
};

export default debounce;