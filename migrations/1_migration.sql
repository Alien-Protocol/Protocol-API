CREATE TABLE wallet (
    address TEXT NOT NULL,
    network TEXT NOT NULL,
    name TEXT NOT NULL ,
    created_at  TIMESTAMP Not NULL DEFAULT NOW() , 
    updated_at TIMESTAMP NOT NULL DEFAULT NOW() , 
    PRIMARY KEY (network , address)
);