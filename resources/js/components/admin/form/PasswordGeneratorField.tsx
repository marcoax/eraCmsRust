// Port of eraCmsPhp PasswordGeneratorObjectObject drawn by GeneratorInputComponent.vue, with the `password` recipe of
// Tools/CodeGeneratorHelper.php drawn in the browser: nothing is sent before the save.
import { useTranslation } from 'react-i18next';
import { GeneratorField } from './CodeGeneratorField';
import type { FieldProps } from './types';

const PASSWORD_LENGTH = 15;
/** One character of each class at least, the rest from all of them. */
const CHARACTER_CLASSES = [
    '0123456789',
    'ABCDEFGHIJKLMNOPQRSTUVWXYZ',
    'abcdefghijklmnopqrstuvwxyz',
    '!?$*#^-_~()[]{}.,:;<>&%@',
];
const UINT32_RANGE = 2 ** 32;

/** A uniform integer below `bound`, from the browser's cryptographic source. */
function randomBelow(bound: number): number {
    const limit = UINT32_RANGE - (UINT32_RANGE % bound);
    const draw = new Uint32Array(1);
    do crypto.getRandomValues(draw);
    while (draw[0] >= limit);
    return draw[0] % bound;
}

const pick = (characters: string) => characters[randomBelow(characters.length)];

export function generatePassword(): string {
    const dictionary = CHARACTER_CLASSES.join('');
    const characters = CHARACTER_CLASSES.map(pick);
    while (characters.length < PASSWORD_LENGTH) characters.push(pick(dictionary));
    for (let index = characters.length - 1; index > 0; index--) {
        const swap = randomBelow(index + 1);
        [characters[index], characters[swap]] = [characters[swap], characters[index]];
    }
    return characters.join('');
}

export default function PasswordGeneratorField(props: FieldProps) {
    const { t } = useTranslation('admin');

    return <GeneratorField {...props} buttonLabel={t('form.generatePassword')} generate={generatePassword} />;
}
