// Port of eraCmsPhp Tools/ValueObject/Form/LinkObject.php: a text input whose label carries the `admin.help.field_link` hint.
import InputField from './InputField';
import type { FieldProps } from './types';

export default function LinkField(props: FieldProps) {
    return <InputField {...props} />;
}
