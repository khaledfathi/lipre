
pub enum ConverterType {
    ToText,
    ToNumber,
}

pub struct PermissionFormat {
    pub text_value: String,
    pub number_value: String,
}

impl PermissionFormat {
    pub fn convert(value: &String, text_type: ConverterType) -> Result<PermissionFormat, String> {
        match text_type {
            ConverterType::ToText => Self::to_text(value),
            ConverterType::ToNumber => Self::to_number(value),
        }
    }

    fn to_number(value: &String) -> Result<PermissionFormat, String> {
        if let Some(c) = value.chars().find(|c| !matches!(c, '-' | 'r' | 'w' | 'x')) {
            return Err(format!(
                "text of permissions format is invalid, wrong character [{}]",
                c
            ));
        }

        let number_value: String = value
            .as_bytes()
            .chunks(3)
            .map(|group| {
                let digit: u8 = group
                    .iter()
                    .map(|&b| match b {
                        b'r' => 4,
                        b'w' => 2,
                        b'x' => 1,
                        _ => 0,
                    })
                    .sum();
                digit.to_string()
            })
            .collect();

        Ok(PermissionFormat {
            text_value: value.clone(),
            number_value: number_value,
        })
    }
    fn to_text(value: &String) -> Result<PermissionFormat, String> {
        if let Some(c) = value.chars().find(|c| !c.is_digit(8)) {
            return Err(format!(
                "number of permissions is invalid, wrong number [{}]",
                c
            ));
        }
        let text_value: Vec<u8> = value.as_bytes().iter().map(|c| c - 48).collect();

        let permistions_list: Vec<&str> = text_value
            .iter()
            .map(|number| match number {
                0b000 => "---",
                0b100 => "r--",
                0b110 => "rw-",
                0b111 => "rwx",
                0b010 => "-w-",
                0b011 => "-wx",
                0b001 => "--x",
                0b101 => "r-x",
                _ => unreachable!("input is validated "),
            })
            .collect();
        let text_value = permistions_list.concat();
        println!("{}", text_value);
        Ok(PermissionFormat {
            text_value: text_value,
            number_value: value.clone(),
        })
    }
}
